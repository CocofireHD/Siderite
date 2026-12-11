# Changelog

## Unreleased

- Core synced with the upstream fixes of 2026-12-01..11 (the 30 Nov snapshot this fork was
  trimmed from): the December security caps (saved NBT and `.dat` reads, wire-count
  preallocation, the control socket), RCON password and `server.toml` handling, save and
  chunk-codec fixes, and the gameplay parity fixes for mobs, blocks, projectiles, commands,
  brewing and world generation between those dates, tests included. Siderite's trimming
  (server-only workspace, packaging, docs) and its Breach fix are kept; the upstream
  launcher, benchmarks and org workflows stay out.
- Fixed #3: a potion saved with the potion's name as its item id (`minecraft:healing`, no
  such item) made the client refuse the login inventory packet. Such a stack now saves,
  loads and sends as `minecraft:potion` with that potion as its contents, so a playerdata
  file already carrying one heals on load instead of locking its owner out.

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
