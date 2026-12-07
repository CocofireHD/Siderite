#!/bin/sh
# Builds the server-only Horizon from this repository and installs horizon-server,
# horizon-engine and horizon-prepare into $PREFIX/bin (default ~/.local/bin).
# Needs Rust 1.95+ (https://rustup.rs). See docs/hosting.md for the server itself.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
command -v cargo >/dev/null || { echo "install: Rust (cargo) is needed: https://rustup.rs" >&2; exit 1; }
cd "$here"
cargo build --release -p horizon-server -p horizon-game --no-default-features --bin horizon-client
cargo build --release -p horizon-prepare
mkdir -p "$prefix/bin"
install -m 755 target/release/horizon-server "$prefix/bin/horizon-server"
install -m 755 target/release/horizon-client "$prefix/bin/horizon-engine"
install -m 755 target/release/horizon-prepare "$prefix/bin/horizon-prepare"
echo "Installed into $prefix/bin: horizon-server, horizon-engine, horizon-prepare"
echo "Next: prepare the game files (docs/hosting.md), then: horizon-server init && horizon-server run"
