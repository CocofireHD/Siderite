use mod_api::{
    CommandInvocation, CommandSource, PermissionLevel, ServerHost, Text, testing::FakeHost,
};
use siderite_plugin_sdk::{Plugin, Registry, api as mod_api, load_server_plugins};
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

fn file(dir: &Path, id: &str, body: &str) {
    fs::write(
        dir.join(format!("{id}.toml")),
        format!("api=1\nid='{id}'\nversion='1'\n{body}"),
    )
    .unwrap();
}

fn with_rules(dir: &Path, test: impl FnOnce(&mut FakeHost)) {
    let entry = load_server_plugins(dir).unwrap().unwrap();
    mod_api::testing::with_dispatch(vec![entry].into(), || test(&mut FakeHost::new()));
}

#[test]
fn cli_scaffolds_a_valid_plugin_without_replacing_edits() {
    let dir = tempdir().unwrap();
    let cli = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_siderite-plugin"));
        command.current_dir(dir.path());
        command
    };
    assert!(
        cli()
            .args(["new", "hello"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let output = cli().arg("check").output().unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("hello 1.0.0"));
    let path = dir.path().join("plugins/hello.toml");
    fs::write(&path, "broken").unwrap();
    assert!(
        !cli()
            .args(["new", "hello"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "broken");
    assert!(!cli().arg("check").output().unwrap().status.success());
}

#[test]
fn absent_directory_has_no_listener() {
    assert!(
        load_server_plugins(&tempdir().unwrap().path().join("plugins"))
            .unwrap()
            .is_none()
    );
}

#[test]
fn dependencies_win_over_priority_and_disabled_plugins_are_absent() {
    let dir = tempdir().unwrap();
    file(dir.path(), "addon", "priority=50\nrequires=['base']");
    file(dir.path(), "base", "priority=1");
    file(dir.path(), "first", "priority=2");
    file(dir.path(), "off", "enabled=false");
    let r = Registry::load(dir.path()).unwrap();
    assert_eq!(
        r.plugins().iter().map(|p| &*p.id).collect::<Vec<_>>(),
        ["first", "base", "addon"]
    );
    file(dir.path(), "base", "requires=['addon']");
    assert!(Registry::load(dir.path()).unwrap_err().contains("circular"));
    file(dir.path(), "base", "enabled=false");
    assert!(Registry::load(dir.path()).unwrap_err().contains("base"));
}

#[test]
fn competing_alias_refuses_both_owners() {
    let dir = tempdir().unwrap();
    file(
        dir.path(),
        "one",
        "[[commands]]\nname='helpme'\naliases=['tips']\naction.reply='a'",
    );
    file(
        dir.path(),
        "two",
        "[[commands]]\nname='tips'\naction.reply='b'",
    );
    let error = Registry::load(dir.path()).unwrap_err();
    assert!(
        ["one", "two", "tips"]
            .iter()
            .all(|word| error.contains(word))
    );
}

#[test]
fn invalid_authority_ambiguous_policy_and_untrusted_command_text_are_rejected() {
    let root = "api=1\nid='test'\nversion='1'\n";
    for rule in [
        "[[commands]]\nname='bad'\npermission=5\naction.reply='a'",
        "[[commands]]\nname='splugins'\naction.reply='b'",
        "[[commands]]\nname='bad'\naction.run=['op {text}']",
        "[[events]]\non='join'\naction.run=['say {player}']",
        "[[events]]\non='timer'\nevery_ticks=0\naction.log='x'",
        "[[events]]\non='timer'\naction.log='x'",
        "[[regions]]\ndimension='world'\nmin=[1,0,0]\nmax=[0,0,0]\ndeny_break=true",
        "[[chat]]\nformatt='bad'",
        "[[xp]]\npercent=10001",
    ] {
        assert!(Plugin::parse(&format!("{root}{rule}")).is_err(), "{rule}");
    }
    assert!(Plugin::parse(&root.replace("api=1", "api=2")).is_err());
}

#[test]
fn examples_register_real_commands_and_match_region_faces() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/plugins");
    with_rules(&dir, |host| {
        let mut commands = Vec::new();
        mod_api::dispatch_register_commands(host, &mut commands);
        assert!(
            commands
                .iter()
                .any(|c| c.usage == "notice <text:text>" && c.level == 2)
        );
        assert!(commands.iter().any(|c| c.usage == "guide" && c.level == 0));
        assert!(
            commands
                .iter()
                .any(|c| c.usage == "splugins reload" && c.level == 4)
        );
    });
    let r = Registry::load(&dir).unwrap();
    let regions = &r
        .plugins()
        .iter()
        .find(|p| p.id == "spawn")
        .unwrap()
        .regions;
    assert!(regions[0].includes("minecraft:overworld", [-16, -64, 16], "minecraft:dirt"));
    assert!(!regions[0].includes("minecraft:overworld", [-17, -64, 16], "minecraft:dirt"));
    assert!(!regions[0].includes("minecraft:the_end", [0, 0, 0], "minecraft:dirt"));
    assert!(!regions[1].includes("minecraft:overworld", [0, 0, 0], "minecraft:dirt"));
    assert!(regions[1].includes(
        "minecraft:overworld",
        [0, 0, 0],
        "minecraft:deepslate_diamond_ore"
    ));
}

fn invoke(host: &mut FakeHost, name: &str, permission: PermissionLevel) -> bool {
    let source = CommandSource::Player {
        player: (host as &dyn ServerHost).player(42).unwrap(),
        permission,
    };
    let cmd = CommandInvocation::new(
        vec![name.into()],
        vec![],
        host.level.level().dimension(),
        [0.; 3],
    );
    let mut ran = false;
    mod_api::dispatch_run_mod_command(host, &source, &cmd, &mut ran);
    ran
}

#[test]
fn command_permissions_aliases_cooldowns_and_fixed_uuid_targets_share_real_dispatch() {
    let dir = tempdir().unwrap();
    file(
        dir.path(),
        "a",
        "[[commands]]\nname='food'\naliases=['snack']\npermission=2\ncooldown_ticks=10\naction.run=['execute as {uuid} run give @s bread 1']\naction.reply='Hi {player}'",
    );
    with_rules(dir.path(), |host| {
        host.players.join(42, 1, host.level.level()).name = "Alex".into();
        let line = "execute as 00000000-0000-0000-0000-00000000002a run give @s bread 1";
        host.commands.known(line);
        assert!(!invoke(host, "unrelated", PermissionLevel::Owners));
        assert!(invoke(host, "food", PermissionLevel::All));
        assert!(host.commands.ran.is_empty());
        assert!(invoke(host, "snack", PermissionLevel::Gamemasters));
        assert_eq!(host.commands.feedback, [Text::literal("Hi Alex")]);
        assert!(invoke(host, "food", PermissionLevel::Gamemasters));
        assert_eq!(host.commands.ran, [line]);
        assert_eq!(host.commands.feedback.len(), 2);
    });
}

#[test]
fn joining_player_receives_a_personal_action_bar() {
    let dir = tempdir().unwrap();
    file(
        dir.path(),
        "hud",
        "[[events]]\non='join'\naction.action_bar='Welcome {player}'",
    );
    with_rules(dir.path(), |host| {
        host.players.join(42, 1, host.level.level());
        mod_api::dispatch_player_logged_in(host, 42, "Alex");
        assert_eq!(
            host.players.get(42).unwrap().action_bar,
            [Text::literal("Welcome Alex")]
        );
    });
}

#[test]
fn chat_stops_on_cancel_and_does_not_expand_user_placeholders() {
    let dir = tempdir().unwrap();
    file(
        dir.path(),
        "chat",
        "[[chat]]\nprefix='!'\ncancel=true\nreply='private: {text}'\n[[chat]]\nformat='{player}: {text}'",
    );
    with_rules(dir.path(), |host| {
        for (raw, denied) in [("!{player}", true), ("{uuid}", false)] {
            let mut message = Text::literal(raw);
            let mut replies = Vec::new();
            let mut cancel = false;
            mod_api::dispatch_server_chat(
                host,
                mod_api::__private::ServerChatCall {
                    player_id: 1,
                    player: 42,
                    username: "Alex",
                    raw_text: raw,
                    message: &mut message,
                    replies: &mut replies,
                    cancel: &mut cancel,
                },
            );
            assert_eq!(cancel, denied);
            if denied {
                assert_eq!(replies, [Text::literal("private: !{player}")]);
            } else {
                assert_eq!(message, Text::literal("Alex: {uuid}"));
            }
        }
    });
}

#[test]
fn filtered_events_and_positive_xp_changes_reach_the_server_host() {
    let dir = tempdir().unwrap();
    file(
        dir.path(),
        "event",
        "[[events]]\non='dimension'\nvalue='minecraft:the_end'\naction.broadcast='{player} entered {value}'\n[[xp]]\npercent=150",
    );
    with_rules(dir.path(), |host| {
        for to in ["minecraft:the_nether", "minecraft:the_end"] {
            mod_api::dispatch_player_changed_dimension(host, 1, "Alex", "minecraft:overworld", to);
        }
        assert_eq!(
            host.messages.broadcast_lines(),
            [Text::literal("Alex entered minecraft:the_end")]
        );
        for (mut amount, result) in [(7, 10), (-1, -1), (i32::MAX, i32::MAX)] {
            let mut cancel = false;
            mod_api::dispatch_player_xp_change(host, 1, 2, "Alex", &mut amount, &mut cancel);
            assert_eq!((amount, cancel), (result, false));
        }
    });
}
