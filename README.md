<p align="center"><img src="assets/logo.svg" alt="Siderite" width="160"></p>

# Siderite

A dedicated Minecraft: Java Edition **26.3** server written in Rust: one native program, no Java, no
launcher. Vanilla 26.3 clients join it as they join a vanilla server.

*(Siderite is an iron ore - the iron that rusts - and "sidereal" is of the stars.)*

This repository is a **server-only fork** of [Horizon](https://github.com/horizon-rust/horizon): the
desktop launcher and client builds are not part of it, and it adds server packaging (install scripts,
Docker, Pterodactyl, systemd), a public README and benchmarks. It is **not** affiliated with Mojang,
Microsoft, or the Horizon Team. See [NOTICE.md](NOTICE.md) and [LICENSE](LICENSE)
(LGPL-3.0-or-later).

> **Not a Paper/Bukkit replacement.** Java plugins do not run here. Horizon has its own native mod
> system (Rust/WASM); see [docs/paper-ledger.md](docs/paper-ledger.md).

> **You need your own Minecraft: Java Edition.** Nothing of Mojang's is shipped: the server reads game
> data prepared from your own copy (see [Setup](#setup)).

## What you get

- **Vanilla 26.3 gameplay**: survival, creative, hardcore, all dimensions, mobs, villagers, redstone.
- **`horizon-server`**: a supervisor with `server.toml`, a CLI, a web panel, a control API, RCON, GS4
  query, backups/restore, a service installer and an MCP server for AI agents.
- **`horizon-engine`**: the headless game engine it runs (the game is the server, no local player).
- **Hosting-ready**: Dockerfile, Pterodactyl egg, AMP template, systemd/launchd/Windows-task install.

## Requirements

- Your own **Minecraft: Java Edition 26.3** (to prepare game data) and **Java 25** (only for that
  preparation step).
- To build: **Rust 1.95+**. To run: a 64-bit Linux, macOS or Windows machine.

## Setup

### 1. Build (or install)

From this repository:

```sh
./install.sh          # Linux/macOS: builds and installs into ~/.local/bin
```
```powershell
.\install.ps1         # Windows
```

Or build by hand:

```sh
cargo build --release -p horizon-server -p horizon-game --no-default-features --bin horizon-client
# horizon-server and horizon-client are in target/release/
# put horizon-client beside horizon-server as horizon-engine (or set engine.path)
```

Docker: `docker build -f packaging/server/Dockerfile -t horizon-server .`
Pterodactyl: import `packaging/server/pterodactyl-egg-standalone.json`.

### 2. Prepare the game files

On the machine that has your Minecraft 26.3 installed:

```sh
horizon-prepare --prepare --server-jar /path/to/26.3/server.jar
```

Copy the prepared `26.3` folder into `resources/` in the server folder (or run
`horizon-server import-resources DIR`). This step needs Java 25.

### 3. Start

```sh
mkdir my-server && cd my-server
horizon-server init      # EULA, world, port, whitelist, operator
horizon-server run       # foreground console; Ctrl-C stops it cleanly
```

Players join at `your-address:25565`. `horizon-server status` shows TPS, players and memory.

## Configuration

One file, `server.toml` (the server writes vanilla's `server.properties` from it). Full reference:
[docs/hosting.md](docs/hosting.md). Highlights:

```toml
[server]
motd = "A Minecraft Server"
port = 25565
max_players = 20
online_mode = true

[engine]
low_memory = false
parallel_tick = false

[backups]
every = "6h"
```

## Benchmarks

See [BENCHMARKS.md](BENCHMARKS.md). In short, on this project's own measurements the server holds
**20 TPS** with a handful of bots while using a few hundred MB of RAM, and the project's documented
comparison against vanilla/Paper/Fabric+Lithium is in
[docs/performance/](docs/performance/). These numbers are from the maintainers' machines, not a
lab; reproduce them with `tools/server_bench.py`.

## Honest limits

- **Not a Paper/Bukkit server**: no Java plugins; native mods only, and their API is still growing.
- **Work in progress**: `accept_older_clients` (26.2 translation), console dimension teleports,
  full management-protocol coverage, live config reload.
- **Gameplay parity gaps** exist (e.g. sculk vibration, some dispenser behaviours, primed TNT and
  hopper cooldowns not saved). See [docs/parity/](docs/parity/) and [KNOWN-GAPS.md](KNOWN-GAPS.md).
- **No prebuilt binaries yet**: build from source (`install.sh`/`install.ps1`)
  or the Dockerfile; releases carry notes only for now.

## Documentation

- [docs/hosting.md](docs/hosting.md) - the owner's guide: settings, commands, panel, backups, Docker.
- [docs/server.md](docs/server.md) - the server's design.
- [docs/api/server-reference.md](docs/api/server-reference.md) - every command, `server.toml` key and API route.
- [docs/anticheat.md](docs/anticheat.md), [docs/pvp.md](docs/pvp.md), [docs/chat-filter.md](docs/chat-filter.md).

## License

[LGPL-3.0-or-later](LICENSE). Minecraft is a trademark of Mojang Studios. This project is not
affiliated with Mojang, Microsoft, or the Horizon Team.
