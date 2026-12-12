//! `/ping` reports the local player's ping (0 ms in this process) to
//! its source only.
use horizon_client::motion::PlayerMotion;
use horizon_core::geometry::Vec3;

#[test]
#[ignore = "daily"]
fn ping_reports_the_local_players_ping() {
    crate::game::native_entity_refs::tests::with_game(|game| {
        game.player = Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
        game.chat_capture = Some(Vec::new());
        assert!(game.run_command("ping"));
        let lines = game.chat_capture.take().unwrap();
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(
            lines[0].translation_key(),
            Some("horizon.command.ping.self")
        );
        assert!(
            lines[0].plain().starts_with("Your ping is"),
            "{}",
            lines[0].plain()
        );
        let ping = lines[0].component();
        assert_eq!(ping["with"][0]["text"], "0 ms", "{ping}");
    });
}
