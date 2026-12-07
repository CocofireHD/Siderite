# Changelog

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
