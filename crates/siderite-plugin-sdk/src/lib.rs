//! Dedicated server plugin SDK for Siderite.
//!
//! Use [`Plugin::parse`] for one TOML file or [`Registry::load`] for a full directory.
//! Rust plugins import [`api`] as `mod_api` and implement [`api::Hooks`]. See
//! `docs/plugins.md` for the event reference and `tools/siderite_plugin.py` for bundling.
//!
//! ```
//! use siderite_plugin_sdk::Plugin;
//! let plugin = Plugin::parse(r#"
//! api = 1
//! id = "helpdesk"
//! version = "1.0.0"
//! [[commands]]
//! name = "rules"
//! action.reply = "Respect other players."
//! "#)?;
//! assert_eq!(plugin.commands[0].name, "rules");
//! # Ok::<(), String>(())
//! ```
#![forbid(unsafe_code)]
pub use mod_api as api;
pub mod config;
mod runtime;

pub use config::{API_VERSION, Plugin, Registry};
pub use runtime::{BRIDGE_ID, load_server_plugins};
