#!/bin/sh
# Builds Siderite and the plugin CLI into $PREFIX/bin (default ~/.local/bin).
# Needs Rust 1.95+ (https://rustup.rs). See docs/hosting.md for the server itself.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
command -v cargo >/dev/null || { echo "install: Rust (cargo) is needed: https://rustup.rs" >&2; exit 1; }
cd "$here"
target=${CARGO_TARGET_DIR:-target}
cargo build --locked --release --target-dir "$target" --no-default-features \
    -p siderite-plugin-sdk --bin siderite-plugin \
    -p horizon-server --bin horizon-server -p horizon-prepare --bin horizon-prepare \
    -p horizon-game --bin horizon-client --features horizon-game/upstream-parallel-mobs
mkdir -p "$prefix/bin"
install -m 755 "$target/release/horizon-server" "$prefix/bin/horizon-server"
install -m 755 "$target/release/horizon-client" "$prefix/bin/horizon-engine"
install -m 755 "$target/release/horizon-prepare" "$prefix/bin/horizon-prepare"
install -m 755 "$target/release/siderite-plugin" "$prefix/bin/siderite-plugin"
echo "Installed into $prefix/bin: horizon-server, horizon-engine, horizon-prepare, siderite-plugin"
echo "Follow the setup steps in README.md to prepare Minecraft 26.3 and start the server."
