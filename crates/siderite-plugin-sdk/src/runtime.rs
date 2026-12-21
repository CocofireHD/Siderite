use crate::config::{Action, Registry, Trigger};
use mod_api::{
    BlockPos, BreakBlockEvent, Command, CommandArgumentValue, CommandSource, EntityPlaceEvent,
    Flow, Hooks, ModEntry, Placement, PlayerAdvancementDoneEvent, PlayerChangedDimensionEvent,
    PlayerDiedEvent, PlayerJumpEvent, PlayerLevelChangeEvent, PlayerLoggedInEvent,
    PlayerLoggedOutEvent, PlayerRespawnedEvent, PlayerXpChangeEvent, RegisterCommandsEvent,
    RunModCommandEvent, ServerChatEvent, ServerHost, ServerStartedEvent, ServerStoppingEvent,
    ServerTickEvent, ServerTickPhase, Text, text::TextContent,
};
use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex, RwLock,
    atomic::{AtomicU64, Ordering},
};

pub const BRIDGE_ID: &str = "siderite_plugins";

/// An absent plugins directory leaves even the hook subscription table unchanged.
pub fn load_server_plugins(path: &Path) -> Result<Option<ModEntry>, String> {
    if !path
        .try_exists()
        .map_err(|e| format!("{}: {e}", path.display()))?
    {
        return Ok(None);
    }
    let rules = Registry::load(path)?;
    log::info!(
        "Siderite plugins: {:?}",
        rules.plugins().iter().map(|p| &p.id).collect::<Vec<_>>()
    );
    Ok(Some(ModEntry::new(
        BRIDGE_ID,
        Box::new(Runtime::new(path, rules)),
    )))
}

struct Runtime {
    dir: PathBuf,
    rules: RwLock<Arc<Registry>>,
    tick: AtomicU64,
    cooldowns: Mutex<HashMap<(u128, usize, usize), u64>>,
}

#[derive(Default)]
struct Context<'a> {
    uuid: Option<u128>,
    name: &'a str,
    value: &'a str,
    text: &'a str,
}

fn uuid_string(id: u128) -> String {
    let hex = format!("{id:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

impl<'a> Context<'a> {
    fn player(uuid: u128, name: &'a str, value: &'a str) -> Self {
        Self {
            uuid: Some(uuid),
            name,
            value,
            text: "",
        }
    }

    // One pass over the template. Substituted text is never interpreted again.
    fn render(&self, mut template: &str) -> String {
        let mut out = String::new();
        while let Some((before, after)) = template.split_once('{') {
            out.push_str(before);
            template = if let Some(tail) = after.strip_prefix("player}") {
                out.push_str(self.name);
                tail
            } else if let Some(tail) = after.strip_prefix("text}") {
                out.push_str(self.text);
                tail
            } else if let Some(tail) = after.strip_prefix("value}") {
                out.push_str(self.value);
                tail
            } else if let Some(tail) = after.strip_prefix("uuid}") {
                if let Some(id) = self.uuid {
                    out.push_str(&uuid_string(id));
                }
                tail
            } else {
                out.push('{');
                after
            };
        }
        out.push_str(template);
        out
    }
}

fn message(key: &str, fallback: &str, arguments: Vec<Text>) -> Text {
    Text::new(TextContent::Translatable {
        key: format!("siderite.plugins.{key}"),
        fallback: Some(fallback.to_owned()),
        arguments,
    })
}

thread_local! { static IN_ACTION: Cell<bool> = const { Cell::new(false) }; }
struct Running;
impl Drop for Running {
    fn drop(&mut self) {
        IN_ACTION.set(false);
    }
}

impl Action {
    fn apply(&self, host: &mut dyn ServerHost, ctx: &Context<'_>, command: bool) {
        // Console actions can synchronously re-enter the same hooks.
        if IN_ACTION.replace(true) {
            return;
        }
        let _running = Running;
        if ctx.uuid.is_none()
            && (self.action_bar.is_some() || self.run.iter().any(|line| line.contains("{uuid}")))
        {
            if command {
                let _ = host.commands().feedback(message(
                    "player_only",
                    "Only players can use this command.",
                    vec![],
                ));
            }
            return;
        }
        for line in &self.run {
            let line = if let Some(id) = ctx.uuid
                && line.contains("{uuid}")
            {
                line.replace("{uuid}", &uuid_string(id))
            } else {
                line.clone()
            };
            if !host.commands().run_command(&line) {
                log::warn!("Siderite plugin command failed: {line}");
                if command {
                    let _ = host.commands().feedback(message(
                        "failed",
                        "The plugin action failed.",
                        vec![],
                    ));
                }
                return;
            }
        }
        if let Some(line) = &self.reply {
            let text = Text::literal(ctx.render(line));
            if command {
                let _ = host.commands().feedback(text);
            } else if let Some(player) = ctx.uuid.and_then(|id| host.player(id)) {
                let _ = player.tell(host, text);
            }
        }
        if let Some(line) = &self.action_bar
            && let Some(player) = ctx.uuid.and_then(|id| host.player(id))
        {
            let _ = player.action_bar(host, Text::literal(ctx.render(line)));
        }
        if let Some(line) = &self.broadcast {
            let rendered = ctx.render(line);
            if !line.contains("{text}") || host.messages().text_allowed(&rendered) == Some(true) {
                let _ = host.messages().broadcast(Text::literal(rendered));
            }
        }
        if let Some(line) = &self.log {
            log::info!("Siderite: {}", ctx.render(line).escape_debug());
        }
    }
}

impl Runtime {
    fn new(dir: &Path, rules: Registry) -> Self {
        Self {
            dir: dir.to_owned(),
            rules: RwLock::new(Arc::new(rules)),
            tick: AtomicU64::new(0),
            cooldowns: Mutex::default(),
        }
    }

    fn snapshot(&self) -> Arc<Registry> {
        self.rules.read().unwrap().clone()
    }

    fn reload(&self) -> Result<(), String> {
        let replacement = Registry::load(&self.dir)?;
        *self.rules.write().unwrap() = Arc::new(replacement);
        self.cooldowns.lock().unwrap().clear();
        Ok(())
    }

    fn emit(&self, host: &mut dyn ServerHost, trigger: Trigger, ctx: Context<'_>) {
        let rules = self.snapshot();
        for p in rules.plugins() {
            for event in &p.events {
                if event.on == trigger
                    && event
                        .value
                        .as_deref()
                        .is_none_or(|value| value == ctx.value)
                    && event
                        .every_ticks
                        .is_none_or(|n| self.tick.load(Ordering::Relaxed).is_multiple_of(n.into()))
                {
                    event.action.apply(host, &ctx, false);
                }
            }
        }
    }

    fn cooldown(&self, key: (u128, usize, usize), duration: u32) -> u64 {
        if duration == 0 {
            return 0;
        }
        let now = self.tick.load(Ordering::Relaxed);
        let mut timers = self.cooldowns.lock().unwrap();
        let end = timers.entry(key).or_default();
        let remaining = end.saturating_sub(now);
        if remaining == 0 {
            *end = now.saturating_add(duration.into());
        }
        remaining
    }

    fn block(
        &self,
        host: &mut dyn ServerHost,
        pos: [i32; 3],
        state: mod_api::BlockState,
        xp: Option<&mut Option<u32>>,
    ) -> bool {
        let rules = self.snapshot();
        if !rules.plugins().iter().any(|p| !p.regions.is_empty()) {
            return false;
        }
        let id = state.block().id(host);
        let mut override_xp = None;
        for r in rules.plugins().iter().flat_map(|p| &p.regions) {
            if !r.includes(host.dimension(), pos, &id) {
                continue;
            }
            let denied = if xp.is_some() {
                r.deny_break
            } else {
                r.deny_place
            };
            if denied {
                if let (Some(line), Some(player)) = (&r.message, host.players().acting_player()) {
                    let _ = player.tell(host, Text::literal(line));
                }
                return true;
            }
            override_xp = override_xp.or(r.break_xp);
        }
        if let (Some(target), Some(amount)) = (xp, override_xp) {
            *target = Some(amount);
        }
        false
    }
}

fn xyz(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

#[mod_api::__subscriptions]
impl Hooks for Runtime {
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend([
            Command::op("splugins", 4),
            Command::op("splugins reload", 4),
        ]);
        for cmd in self.snapshot().plugins().iter().flat_map(|p| &p.commands) {
            for name in cmd.names() {
                let usage = if cmd.text {
                    format!("{name} <text:text>")
                } else {
                    name.to_owned()
                };
                event.commands.push(Command::op(&usage, cmd.permission));
            }
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let path = &event.command.literals;
        let Some(root) = path.first() else {
            return Flow::Continue;
        };
        let level = event.source.permission().level();
        if root == "splugins" {
            if level < 4 || IN_ACTION.get() {
                return Flow::Cancel;
            }
            if path.get(1).is_some_and(|s| s == "reload") {
                if let Err(e) = self.reload() {
                    log::error!("Siderite plugin reload refused: {e}");
                    let _ = host.commands().feedback(message(
                        "refused",
                        "Plugin reload failed. Previous rules remain active. See the server log.",
                        vec![],
                    ));
                    return Flow::Cancel;
                }
                host.commands().refresh_commands();
            }
            let rules = self.snapshot();
            let list = rules
                .plugins()
                .iter()
                .map(|p| format!("{} {}", p.id, p.version))
                .collect::<Vec<_>>()
                .join(", ");
            let _ = host.commands().feedback(message(
                "list",
                "Plugins (%s): %s",
                vec![
                    Text::literal(rules.plugins().len().to_string()),
                    Text::literal(list),
                ],
            ));
            return Flow::Cancel;
        }
        let rules = self.snapshot();
        let Some(&(owner, index)) = rules.commands.get(root) else {
            return Flow::Continue;
        };
        let cmd = &rules.plugins[owner].commands[index];
        if level < cmd.permission || IN_ACTION.get() {
            return Flow::Cancel;
        }
        let text = match (cmd.text, event.command.argument("text")) {
            (true, Some(CommandArgumentValue::String(s))) if event.command.arguments.len() == 1 => {
                s.as_str()
            }
            (false, None) if event.command.arguments.is_empty() => "",
            _ => return Flow::Continue,
        };
        if path.len() != 1 {
            return Flow::Continue;
        }
        let mut ctx = Context {
            text,
            ..Default::default()
        };
        let name;
        if let CommandSource::Player { player, .. } = event.source {
            let id = player.uuid();
            let wait = self.cooldown((id, owner, index), cmd.cooldown_ticks);
            if wait > 0 {
                let _ = host.commands().feedback(message(
                    "cooldown",
                    "Try again in %s ticks.",
                    vec![Text::literal(wait.to_string())],
                ));
                return Flow::Cancel;
            }
            name = player.name(host).unwrap_or_default();
            ctx.name = &name;
            ctx.uuid = Some(id);
        }
        cmd.action.apply(host, &ctx, true);
        Flow::Cancel
    }

    fn server_chat(&self, _: &mut dyn ServerHost, event: &mut ServerChatEvent<'_>) -> Flow {
        let ctx = Context {
            text: event.raw_text,
            ..Context::player(event.player, event.username, "")
        };
        let mut formatted = false;
        for rule in self.snapshot().plugins().iter().flat_map(|p| &p.chat) {
            if rule
                .contains
                .as_ref()
                .is_some_and(|s| !ctx.text.contains(s))
                || rule
                    .prefix
                    .as_ref()
                    .is_some_and(|s| !ctx.text.starts_with(s))
            {
                continue;
            }
            if let Some(line) = &rule.reply {
                event.replies.push(Text::literal(ctx.render(line)));
            }
            if rule.cancel {
                return Flow::Cancel;
            }
            if let Some(line) = &rule.format
                && !formatted
            {
                *event.message = Text::literal(ctx.render(line));
                formatted = true;
            }
        }
        Flow::Continue
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        self.emit(host, Trigger::Start, Context::default());
    }
    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        self.emit(host, Trigger::Stop, Context::default());
    }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            let tick = self.tick.fetch_add(1, Ordering::Relaxed) + 1;
            if tick.is_multiple_of(1200) {
                self.cooldowns.lock().unwrap().retain(|_, end| *end > tick);
            }
            self.emit(host, Trigger::Timer, Context::default());
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        self.emit(host, Trigger::Join, Context::player(e.player, e.name, ""));
    }
    fn player_logged_out(&self, host: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        self.emit(host, Trigger::Quit, Context::player(e.player, e.name, ""));
    }
    fn player_respawned(&self, host: &mut dyn ServerHost, e: &mut PlayerRespawnedEvent<'_>) {
        self.emit(
            host,
            Trigger::Respawn,
            Context::player(e.player, e.name, ""),
        );
    }
    fn player_died(&self, host: &mut dyn ServerHost, e: &mut PlayerDiedEvent<'_>) {
        let name = host
            .player(e.player)
            .and_then(|p| p.name(host))
            .unwrap_or_default();
        self.emit(
            host,
            Trigger::Death,
            Context::player(e.player, &name, e.cause.unwrap_or_default()),
        );
    }
    fn player_advancement_done(
        &self,
        host: &mut dyn ServerHost,
        e: &mut PlayerAdvancementDoneEvent<'_>,
    ) {
        self.emit(
            host,
            Trigger::Advancement,
            Context::player(e.player, e.name, e.advancement),
        );
    }
    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        self.emit(
            host,
            Trigger::Dimension,
            Context::player(e.player, e.name, e.to),
        );
    }
    fn player_jump(&self, host: &mut dyn ServerHost, e: &mut PlayerJumpEvent<'_>) {
        self.emit(host, Trigger::Jump, Context::player(e.player, e.name, ""));
    }
    fn player_level_change(&self, host: &mut dyn ServerHost, e: &mut PlayerLevelChangeEvent<'_>) {
        self.emit(
            host,
            Trigger::Level,
            Context::player(e.player, e.name, &e.to.to_string()),
        );
    }
    fn player_xp_change(&self, host: &mut dyn ServerHost, e: &mut PlayerXpChangeEvent<'_>) -> Flow {
        if e.amount > 0
            && let Some(xp) = self
                .snapshot()
                .plugins()
                .iter()
                .flat_map(|p| &p.xp)
                .find(|xp| {
                    xp.dimension
                        .as_deref()
                        .is_none_or(|id| id == host.dimension())
                })
        {
            e.amount =
                (i64::from(e.amount) * i64::from(xp.percent) / 100).min(i32::MAX.into()) as i32;
            if e.amount == 0 {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }
    fn break_block(&self, host: &mut dyn ServerHost, e: &mut BreakBlockEvent<'_>) -> Flow {
        if self.block(host, e.pos, e.state, Some(e.exp_to_drop)) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn entity_place(&self, host: &mut dyn ServerHost, e: &mut EntityPlaceEvent) -> Flow {
        let denied = match &e.placement {
            Placement::Multi(all) => all
                .iter()
                .any(|part| self.block(host, xyz(part.pos), part.state, None)),
            _ => self.block(host, xyz(e.pos), e.state, None),
        };
        if denied { Flow::Cancel } else { Flow::Continue }
    }
}
