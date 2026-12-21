//! Versioned, data-only plugins. Validation is shared by the CLI and the server.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const API_VERSION: u32 = 1;
const MAX_BYTES: u64 = 256 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    pub api: u32,
    pub id: String,
    pub version: String,
    #[serde(default = "enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub commands: Vec<Command>,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub chat: Vec<Chat>,
    #[serde(default)]
    pub regions: Vec<Region>,
    #[serde(default)]
    pub xp: Vec<Experience>,
}

fn enabled() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub permission: u8,
    #[serde(default)]
    pub text: bool,
    #[serde(default)]
    pub cooldown_ticks: u32,
    pub action: Action,
}

impl Command {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(self.aliases.iter().map(String::as_str))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub reply: Option<String>,
    pub action_bar: Option<String>,
    pub broadcast: Option<String>,
    pub log: Option<String>,
    #[serde(default)]
    pub run: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Start,
    Stop,
    Join,
    Quit,
    Respawn,
    Death,
    Advancement,
    Dimension,
    Level,
    Jump,
    Timer,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub on: Trigger,
    pub every_ticks: Option<u32>,
    pub value: Option<String>,
    pub action: Action,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chat {
    pub contains: Option<String>,
    pub prefix: Option<String>,
    pub format: Option<String>,
    pub reply: Option<String>,
    #[serde(default)]
    pub cancel: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub dimension: String,
    pub min: [i32; 3],
    pub max: [i32; 3],
    #[serde(default)]
    pub blocks: Vec<String>,
    #[serde(default)]
    pub deny_break: bool,
    #[serde(default)]
    pub deny_place: bool,
    pub break_xp: Option<u32>,
    pub message: Option<String>,
}

impl Region {
    pub fn includes(&self, dimension: &str, pos: [i32; 3], block: &str) -> bool {
        self.dimension == dimension
            && (0..3).all(|i| (self.min[i]..=self.max[i]).contains(&pos[i]))
            && (self.blocks.is_empty() || self.blocks.iter().any(|id| id == block))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub dimension: Option<String>,
    pub percent: u16,
}

pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-')
}

impl Action {
    fn validate(&self, has_player: bool) -> Result<(), String> {
        if self.reply.is_none()
            && self.action_bar.is_none()
            && self.log.is_none()
            && self.broadcast.is_none()
            && self.run.is_empty()
        {
            return Err("action has no effects".into());
        }
        if !has_player && (self.reply.is_some() || self.action_bar.is_some()) {
            return Err("reply and action_bar need a connected recipient".into());
        }
        for line in &self.run {
            if line.trim().is_empty()
                || line.trim_start().starts_with('/')
                || line.contains(['\n', '\r'])
                || line.contains("{player}")
                || line.contains("{text}")
                || line.contains("{value}")
                || (line.contains("{uuid}") && !has_player)
            {
                return Err("run expects single console lines without a slash. Only {uuid} may be substituted, with a connected recipient".into());
            }
        }
        Ok(())
    }
}

impl Plugin {
    /// Parse and validate one plugin. Use Registry::load for cross-plugin checks.
    pub fn parse(source: &str) -> Result<Self, String> {
        let plugin: Self = toml::from_str(source).map_err(|e| e.to_string())?;
        if plugin.api != API_VERSION {
            return Err(format!(
                "unsupported api {} (expected {API_VERSION})",
                plugin.api
            ));
        }
        if !valid_id(&plugin.id) || plugin.version.trim().is_empty() {
            return Err("invalid plugin id or empty version".into());
        }
        let mut names = BTreeSet::new();
        for cmd in &plugin.commands {
            if cmd.permission > 4 {
                return Err(format!("{}: permission must be 0..4", cmd.name));
            }
            for name in cmd.names() {
                if !valid_id(name) || name == "splugins" || !names.insert(name) {
                    return Err(format!("invalid, reserved or duplicate command: {name}"));
                }
            }
            cmd.action.validate(true)?;
        }
        for event in &plugin.events {
            if event.every_ticks == Some(0)
                || (event.on == Trigger::Timer) != event.every_ticks.is_some()
            {
                return Err("only timer requires a positive every_ticks".into());
            }
            if event.value.is_some()
                && !matches!(
                    event.on,
                    Trigger::Advancement | Trigger::Dimension | Trigger::Death | Trigger::Level
                )
            {
                return Err("value needs an advancement, dimension, death or level event".into());
            }
            event.action.validate(!matches!(
                event.on,
                Trigger::Start | Trigger::Stop | Trigger::Timer | Trigger::Quit
            ))?;
        }
        for chat in &plugin.chat {
            if chat.cancel && chat.format.is_some()
                || !chat.cancel && chat.format.is_none() && chat.reply.is_none()
            {
                return Err(
                    "chat needs cancel, format or reply. A cancelled line cannot have a format"
                        .into(),
                );
            }
        }
        for region in &plugin.regions {
            if region.dimension.is_empty()
                || (0..3).any(|i| region.min[i] > region.max[i])
                || !(region.deny_break || region.deny_place || region.break_xp.is_some())
                || (region.deny_break && region.break_xp.is_some())
                || region.break_xp.is_some_and(|xp| xp > 10000)
            {
                return Err("invalid region bounds or policy (break_xp must be 0..10000 and requires breaking)".into());
            }
        }
        if plugin.xp.iter().any(|e| e.percent > 10000) {
            return Err("xp percent must be 0..10000".into());
        }
        Ok(plugin)
    }
}

/// A fully validated, dependency-ordered snapshot. A failed reload never partially installs a plugin.
#[derive(Debug, Default)]
pub struct Registry {
    pub(crate) plugins: Vec<Plugin>,
    pub(crate) commands: BTreeMap<String, (usize, usize)>,
}

impl Registry {
    pub fn plugins(&self) -> &[Plugin] {
        &self.plugins
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut files = entries
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        files.sort();
        let mut plugins = Vec::new();
        for path in files {
            if path.extension().is_none_or(|ext| ext != "toml") {
                continue;
            }
            let meta = path
                .symlink_metadata()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if !meta.is_file() || meta.len() > MAX_BYTES {
                return Err(format!(
                    "{}: expected a regular file up to 256 KiB",
                    path.display()
                ));
            }
            let plugin = fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|s| Plugin::parse(&s))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if plugin.enabled {
                plugins.push(plugin);
            }
        }
        Self::resolve(plugins)
    }

    fn resolve(mut pending: Vec<Plugin>) -> Result<Self, String> {
        let mut registry = Self::default();
        pending.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        let mut loaded = BTreeSet::new();
        while !pending.is_empty() {
            let Some(i) = pending
                .iter()
                .position(|p| p.requires.iter().all(|id| loaded.contains(id)))
            else {
                let deps = pending
                    .iter()
                    .map(|p| format!("{} requires {:?}", p.id, p.requires))
                    .collect::<Vec<_>>();
                return Err(format!(
                    "missing, disabled or circular dependencies: {}",
                    deps.join(", ")
                ));
            };
            let plugin = pending.remove(i);
            if !loaded.insert(plugin.id.clone()) {
                return Err(format!("duplicate plugin id: {}", plugin.id));
            }
            for (index, command) in plugin.commands.iter().enumerate() {
                for name in command.names() {
                    if let Some((other, _)) = registry
                        .commands
                        .insert(name.to_owned(), (registry.plugins.len(), index))
                    {
                        return Err(format!(
                            "command {name} is owned by both {} and {}",
                            registry.plugins[other].id, plugin.id
                        ));
                    }
                }
            }
            registry.plugins.push(plugin);
        }
        Ok(registry)
    }
}
