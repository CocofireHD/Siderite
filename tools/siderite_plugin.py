"""Scaffold trusted Rust plugins or compile a set into a separate Siderite engine."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SDK = ROOT / "crates/siderite-plugin-sdk"
EXE = ".exe" if os.name == "nt" else ""


def quote(value):
    return json.dumps(str(value), ensure_ascii=False)


def valid_id(name):
    if (not re.fullmatch(r"[a-z][a-z0-9_]{0,63}", name)
            or re.fullmatch(r"con|prn|aux|nul|com[1-9]|lpt[1-9]|splugins|siderite_plugins", name)):
        raise ValueError(f"invalid or reserved Rust plugin id: {name}")
    return name


def new(folder):
    name = valid_id(folder.name)
    try:
        sdk = os.path.relpath(SDK, folder)
    except ValueError:  # different Windows drives
        sdk = SDK
    cargo = f"""[package]
name = "siderite_{name}"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
siderite-plugin-sdk = {{ path = {quote(sdk)} }}

[workspace]
"""
    template = (SDK / "templates/native.rs").read_text(encoding="utf-8")
    folder.mkdir(parents=True, exist_ok=False)
    (folder / "src").mkdir()
    (folder / "src/lib.rs").write_text(template.replace("myplugin", name), encoding="utf-8")
    (folder / "Cargo.toml").write_text(cargo, encoding="utf-8")
    print(f"Created {folder}. Edit src/lib.rs and run the bundle command.")


def manifest(folder):
    name = valid_id(folder.name)
    cargo = tomllib.loads((folder / "Cargo.toml").read_text(encoding="utf-8"))
    package = cargo["package"]
    if not (folder / "src/lib.rs").is_file() or package["name"] != f"siderite_{name}":
        raise ValueError(f"{folder}: expected src/lib.rs and package siderite_{name}")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", package["version"]):
        raise ValueError(f"{folder}: expected a major.minor.patch version")
    return name, package["version"]


def project(build, plugins):
    # Keep the engine's patches and build profiles. A fresh workspace lets authors
    # supply unrelated crates without editing Siderite or running plugin discovery at build time.
    workspace = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    config = tomllib.loads(workspace)
    lines = ['[workspace]', 'resolver = "2"', '[package]', 'name = "siderite-custom-engine"',
             'version = "0.1.0"', 'edition = "2024"', '[dependencies]']
    for crate in ("horizon-game", "horizon-mod-host", "horizon-client", "siderite-plugin-sdk"):
        features = ', features = ["upstream-parallel-mobs"]' if crate == "horizon-game" else ''
        lines.append(f'{crate} = {{ path = {quote(ROOT / "crates" / crate)}, default-features = false{features} }}')
    entries, built = [], []
    for i, (name, (folder, version)) in enumerate(plugins.items()):
        lines.append(f'p{i} = {{ path = {quote(folder)}, package = "siderite_{name}" }}')
        entries.append(f'ModEntry::new("{name}", p{i}::hooks())')
        built.append(f'BuiltMod {{ id: "{name}", version: "{version}", side: Side::Server }}')
    lines.append("[patch.crates-io]")
    for crate, patch in config["patch"]["crates-io"].items():
        lines.append(f'{crate} = {{ path = {quote(ROOT / patch["path"])} }}')
    lines.append(workspace[workspace.index("[profile.dev]"):])
    (build / "Cargo.toml").write_text("\n".join(lines), encoding="utf-8")
    shutil.copyfile(ROOT / "Cargo.lock", build / "Cargo.lock")
    # Match the standard game's guest stack reservation, including MSVC and macOS.
    (build / "build.rs").write_text(f"""
#[path = {quote((ROOT / "packaging/executable_link.rs").as_posix())}]
mod executable_link;
fn main() {{
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    for arg in executable_link::arguments(&os, &env) {{
        println!("cargo:rustc-link-arg={{arg}}");
    }}
}}
""", encoding="utf-8")
    (build / "src").mkdir()
    (build / "src/main.rs").write_text(f"""
use siderite_plugin_sdk::api::{{ModEntry, Side, __private::native::BuiltMod}};
static BUILT: &[BuiltMod] = &[{", ".join(built)}];
static MARK: [u8; horizon_game::GAME_IDENTITY.len()] = horizon_game::GAME_IDENTITY;
fn main() {{
    horizon_game::run_main(|| {{
        std::hint::black_box(&MARK);
        horizon_game::give_menu_look();
        horizon_mod_host::exit_if_compile_child();
        let startup = horizon_client::entry::prepare();
        if startup.launch().installation_side() != Side::Server {{
            eprintln!("This plugin engine requires --dedicated");
            std::process::exit(2);
        }}
        horizon_mod_host::main_with(vec![{", ".join(entries)}], &[], BUILT, startup);
    }});
}}
""", encoding="utf-8")


def bundle(folders, output, profile):
    if output.exists():
        raise ValueError(f"{output}: choose a new output directory")
    plugins = {}
    for folder in folders:
        name, version = manifest(folder)
        if name in plugins:
            raise ValueError(f"duplicate plugin {name}")
        plugins[name] = (folder.resolve(), version)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    pin = (ROOT / "crates/horizon-mod-package/src/mixins_tool.rs").read_text(encoding="utf-8")
    mixins = re.search(r'pub const REV: &str = "([0-9a-f]{40})"', pin)[1]
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    target.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=target, prefix="plugin-build-") as tmp:
        build = Path(tmp)
        project(build, plugins)
        subprocess.run(["cargo", "build", "--manifest-path", str(build / "Cargo.toml"),
                        "--target-dir", str(target), "--profile", profile, "--message-format=json-render-diagnostics"],
                       cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
        binary = target / ("debug" if profile == "dev" else profile) / ("siderite-custom-engine" + EXE)
        output.mkdir(parents=True, exist_ok=False)
        for name, (folder, version) in plugins.items():
            dest = output / "horizon-native-mods" / name
            (dest / "src").mkdir(parents=True)
            # Package discovery needs a Rust package marker. Keep private source out of the bundle.
            (dest / "src/lib.rs").write_text("// Linked into horizon-engine.\n", encoding="utf-8")
            (dest / "Cargo.toml").write_text(
                f'[package]\nname = "siderite_{name}"\nversion = "{version}"\n', encoding="utf-8")
            (dest / "horizon-mod.toml").write_text(f"""id = "{name}"
name = "{name}"
version = "{version}"
api = "0.2"
side = "server"
capabilities = ["registries"]
[native]
game = "26.3"
horizon = "{revision}"
mixins = "{mixins}"
""", encoding="utf-8")
        shutil.copy2(binary, output / ("horizon-engine" + EXE))
    print(f"Built {', '.join(plugins)} in {output}. Keep horizon-native-mods beside the engine.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("new", help="create a Rust plugin").add_argument("folder", type=Path)
    compile_cmd = commands.add_parser("bundle", help="compile trusted Rust plugins into a new engine")
    compile_cmd.add_argument("folders", type=Path, nargs="+")
    compile_cmd.add_argument("--out", type=Path, required=True)
    compile_cmd.add_argument("--profile", choices=["dev", "fast", "release"], default="fast")
    args = parser.parse_args()
    if args.action == "new":
        new(args.folder)
    else:
        bundle(args.folders, args.out, args.profile)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"siderite-plugin: {error}")
