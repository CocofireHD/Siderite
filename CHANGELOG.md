# Changelog

## Unreleased

- Dedicated servers can load [TOML plugins](docs/plugins.md), refresh their commands and rules
  with `splugins reload`, and build custom engines using the Rust plugin SDK.

## 0.1.3 - 2026-12-12

- Bugfix-only upstream sync (#13): 199 upstream bug, fix, parity and security
  cherry-picks for server code (2026-12-01 to 2026-12-11), plus Siderite's own
  potion-id repair, parallel natural spawning (on by default), tick-budget
  chunk-admission pacing and bounded autosaves.
- Riders and standers on a happy ghast are no longer kicked after a few
  seconds for "flying" (#15).
- No more false lagbacks at fast flight on slow servers (#16): a batch of
  move packets is now credited with the client ticks the elapsed server tick
  spanned, and moves stopped by blocks in chunks the server has not sent to
  the player yet are accepted instead of teleported back.
- New `/ping [player]` command (#16), like Purpur's, beside `/tps`: it reports
  the smoothed keep-alive round trip, coloured by `ping_color`.
- Less tick work (#16): chunk postprocessing, climbable checks, sculk events
  and entity tracking no longer rescan everything each tick.

## 0.1.2 - 2026-12-12

- Linux aarch64 server archive (`siderite-server-linux-aarch64.tar.gz`) built alongside x86_64 in CI.
- `/tps` and `/tpsbar` text now falls back to English on clients without Horizon's strings, instead of showing the raw translation key.

## 0.1.1 - 2026-12-12

- Automatic updates: at startup (and then every 6 hours) the server checks for a newer signed
  release and, while `updates.auto_download` is on in `server.toml` (the default), downloads it,
  backs up the world and restarts the game on it as soon as no players are online, going back to
  the old release by itself if the new game doesn't come up. Set it to `false` to only be told.
  Update downloads come from the upstream horizon-rust/horizon releases.
- Purpur-style `/tps` and `/tpsbar` on every server kind (integrated, LAN host, dedicated).
- A thrown ender pearl now holds its chunk while its owner is online.
- A hoglin sinks through lava instead of bobbing at its surface.

## 0.1.0 - 2026-12-07

The first public release of Siderite, the server-only build of this fork.

- The build is trimmed to the dedicated server: `horizon-server` (supervisor, CLI, panel, API,
  RCON, query, backups) and `horizon-engine` (the headless game, built from `horizon-game` with
  `--no-default-features`). The desktop launcher and client packaging are not part of this
  repository.
- Server packaging: `install.sh`, `install.ps1`, Dockerfile (`packaging/server/Dockerfile`), a
  standalone Pterodactyl egg (`packaging/server/pterodactyl-egg-standalone.json`), the AMP template,
  and `horizon-server service install` for systemd/launchd/Windows.
- Documentation: a server README, `NOTICE.md` (attribution), `BENCHMARKS.md`, and the project's
  own `docs/hosting.md`, `docs/server.md` and `docs/api/server-reference.md`.
- CI: one `server` workflow that builds the server and the headless engine.

Known limits are listed in `KNOWN-GAPS.md` and `docs/hosting.md`.
