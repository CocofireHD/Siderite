//! Try /myplugin in chat or in the server console.
use mod_api::{Command, Flow, Hooks, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Text};
use siderite_plugin_sdk::api as mod_api;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
struct Counter(AtomicU64);

#[mod_api::horizon_mod]
impl Hooks for Counter {
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("myplugin"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals != ["myplugin"] || !event.command.arguments.is_empty() {
            return Flow::Continue;
        }
        let count = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = host
            .commands()
            .feedback(Text::literal(format!("myplugin #{count}")));
        Flow::Cancel
    }
}
