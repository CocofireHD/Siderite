#![forbid(unsafe_code)]
use siderite_plugin_sdk::{Registry, config::valid_id};
use std::{env, fs, io::Write, path::Path, process::ExitCode};

const HELP: &str =
    "siderite-plugin new <id> [plugins-directory]\nsiderite-plugin check [plugins-directory]";

fn run(args: &[String]) -> Result<(), String> {
    let dir = |index| args.get(index).map_or(Path::new("plugins"), Path::new);
    match args.first().map(String::as_str) {
        Some("new") if (2..=3).contains(&args.len()) => {
            let id = &args[1];
            if !valid_id(id) || id == "splugins" {
                return Err(format!("invalid or reserved id: {id}"));
            }
            let path = dir(2).join(format!("{id}.toml"));
            let template = include_str!("../templates/starter.toml").replace("myplugin", id);
            fs::create_dir_all(dir(2))
                .and_then(|_| fs::File::create_new(&path))
                .and_then(|mut file| file.write_all(template.as_bytes()))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            println!("{}", path.display());
        }
        Some("check") if args.len() <= 2 => {
            let rules = Registry::load(dir(1))?;
            for plugin in rules.plugins() {
                let names = plugin
                    .commands
                    .iter()
                    .flat_map(|cmd| cmd.names())
                    .collect::<Vec<_>>();
                println!(
                    "{} {}  {:?}  events={} chat={} regions={} xp={}",
                    plugin.id,
                    plugin.version,
                    names,
                    plugin.events.len(),
                    plugin.chat.len(),
                    plugin.regions.len(),
                    plugin.xp.len()
                );
            }
            println!("{} enabled", rules.plugins().len());
        }
        Some("--help" | "-h") | None => println!("{HELP}"),
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
