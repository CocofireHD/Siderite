# Announcement drafts

## X launch post

Publish the tested source first. Attach [siderite-benchmark.png](siderite-benchmark.png).

> I threw 50 bots at a Minecraft server written in Rust. Three runs on my PC averaged 19.6 ms per tick. Run 2 got messy.
>
> Meet Siderite, my early server fork of Horizon. Bring your own copy of Java Edition 26.3. No Java plugins.
>
> https://github.com/CocofireHD/Siderite

**Image description**

Three local runs with 50 bots on Windows. Runs 1 and 3 stayed between 13 and 22 ms
per tick on average. Run 2 peaked at 42.7 ms in one sample. The dashed line marks
the 50 ms budget for 20 ticks per second.

**First reply**

> Ryzen 5 7600X, 10-chunk view and simulation. All 50 bots joined every run. Scripted movement triggered prediction flags but zero pullbacks. One window hit 88.6 ms at P99.
>
> What should I stress next, a redstone clock or a mob farm?
>
> https://github.com/CocofireHD/Siderite/blob/main/BENCHMARKS.md

## Earlier launch drafts

These notes describe v0.1.0. Use the current README for setup.

## GitHub release (v0.1.0 notes)

> **Siderite 0.1.0** - a server-only Minecraft: Java Edition 26.3 server in Rust.
>
> One native program, no Java, no launcher: `horizon-server` (supervisor, CLI, panel,
> API, RCON, query, backups) and `horizon-engine` (the headless game). Vanilla 26.3
> clients join it.
>
> - Install: `./install.sh` (or `install.ps1`), the Dockerfile, or the standalone
>   Pterodactyl egg.
> - You must supply your own Minecraft 26.3 game data - nothing of Mojang's is
>   distributed.
> - Not a Paper/Bukkit replacement: Java plugins do not run; Horizon's native mod
>   system is the mod route.
> - Early: see `KNOWN-GAPS.md`.
>
> Based on [Horizon](https://github.com/horizon-rust/horizon), LGPL-3.0-or-later.

## Discord (short)

> **Siderite 0.1.0 is out** - a Minecraft 26.3 dedicated server in Rust, no Java.
> `horizon-server` + `horizon-engine`, one `server.toml`, with a web panel, RCON, backups,
> a Dockerfile and a Pterodactyl egg.
> Bring your own Minecraft copy (nothing of Mojang's is shipped), and it is not a Paper
> replacement - Java plugins don't run.
> Repo: https://github.com/CocofireHD/Siderite - read KNOWN-GAPS.md first.
> Feedback and bug reports: GitHub issues (there are forms) or Discussions.

## Reddit r/admincraft

**Title:** Siderite - a Minecraft 26.3 server written in Rust (no Java), now public

> I've been working on the server side of Horizon, an open-source from-scratch
> Minecraft reimplementation in Rust, and I've cut a server-only build called Siderite.
>
> What it is: `horizon-server` (a supervisor with one TOML config, a CLI, a web panel, a
> control API, RCON, GS4 query, backups/restore, systemd/launchd/Windows task install) and
> `horizon-engine` (the headless game). Vanilla 26.3 clients join.
>
> What it is not: a Paper replacement. Java plugins do not run - Horizon has its own
> native (Rust/WASM) mod API and it's still growing. And you need your own Minecraft
> 26.3 to prepare the game data; nothing of Mojang's is distributed.
>
> Hosting bits: Dockerfile, standalone Pterodactyl egg, AMP template, install scripts.
>
> It's early - known gaps are in KNOWN-GAPS.md (some parity holes, no live config
> reload, 26.2 client support is WIP). I'd rather publish the gaps than pretend.
>
> Repo: https://github.com/CocofireHD/Siderite
> Happy to answer questions, and very happy about reproducible bug reports.

## Hacker News (Show HN)

**Title:** Show HN: Siderite - a Minecraft 26.3 server in Rust, no Java

> Horizon is a from-scratch Minecraft 26.3 implementation in Rust; I've published a
> server-only build called Siderite.
>
> It's the game itself run headless, not a protocol shim: worldgen, mobs, redstone and
> the vanilla packet format, with a supervisor (`horizon-server`) around it that owns
> config, the console, a web panel, RCON, query, backups and updates.
>
> Node data is prepared from your own Minecraft copy with `horizon-prepare` - no Mojang
> files are distributed - and it speaks the vanilla protocol, so normal 26.3 clients
> join.
>
> It is early and honest about it: not a Bukkit/Paper plugin host (it has its own native
> mod API), some parity gaps are documented. I'm happy to talk about the architecture,
> the performance work, or what's left.
>
> https://github.com/CocofireHD/Siderite

## Modrinth / CurseForge listing (server project)

> **Siderite** - a high-performance Minecraft 26.3 dedicated server in Rust (no Java),
> with a web panel, RCON, query, backups and Pterodactyl/Docker packaging.
> Requires your own Minecraft copy to prepare game data. Not a Paper/Bukkit server:
> Java plugins are not supported; native mods only. Early-stage: check the known gaps.
> Source: https://github.com/CocofireHD/Siderite (LGPL-3.0-or-later).

## What not to say

- Don't call it "the fastest server" or compare numbers you have not measured on the
  same machine and workload.
- Don't say "Paper compatible", "supports plugins", or "drop-in replacement".
- Don't imply it ships Minecraft or that it works without your own copy.
- Don't imply it's official Horizon or affiliated with Mojang.
