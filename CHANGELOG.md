# Changelog

## Unreleased

- Completed logins now wait for space in the server's incoming queue during
  busy ticks. Large groups share encoded locator bar updates and reuse worker
  buffers. The [1,000-bot stress test](BENCHMARKS.md#1000-bots-on-windows-11)
  records how many players stayed online and how long each server tick took.
- Dedicated servers can enable [item tracking](docs/antidupe.md) in `server.toml`.
  Alert mode reports suspicious copies to operators. Eager chunk saves now stamp
  stacks before taking the snapshot and update the ledger after the write succeeds.
  On Windows the ledger can now rotate its history in folders that deny hard links.
- Ominous spawners fire tridents with the spawner as their owner. Inventory pickup
  respects the stack's own size limit and rolls back a partial trident pickup.
- Remote console commands now return feedback even with player feedback switched off.
- Idle levels skip unnecessary portal and sculk entity scans. Mob collision checks,
  nearest-player searches and outgoing attribute updates do less work. Server profiles
  now separate ID assignment, streaming, scoreboards, distant terrain and network flushes.

- Grounded Riptide launches now use the same push calculation as Minecraft 26.3
  and resolve the initial lift against nearby blocks and entities. Boarding a
  boat or minecart clears the fall distance when the player stays seated.
- Sending terrain packs section palettes without a temporary list of IDs and
  compacts the outgoing queue once per batch. Moves through open space avoid
  building an unused collision shape.
- Scheduled block and fluid ticks skip the deadline scan when nothing can be
  due. Random ticks borrow sections during parallel preparation and look up the
  next ticking section directly in the mask.
- The supervisor checks `server.toml` before stopping the game for a requested
  restart or restore. A failed check cancels the queued operation.
- On Windows, region rewrites can finish on volumes where creating hard links
  is denied. A competing writer's region still takes precedence.
- The Windows and Unix installers now build the supervisor, headless engine and
  preparer together. Source and Docker builds enable parallel mob spawning.

These are 26.3 server backports from [Horizon](https://github.com/horizon-rust/horizon).
The source changes are [#21852](https://github.com/horizon-rust/horizon/pull/21852),
[#22228](https://github.com/horizon-rust/horizon/pull/22228),
[#23397](https://github.com/horizon-rust/horizon/pull/23397),
the section lookup and borrowing parts of [#23815](https://github.com/horizon-rust/horizon/pull/23815),
the Riptide portion of [#24079](https://github.com/horizon-rust/horizon/pull/24079),
[#24120](https://github.com/horizon-rust/horizon/pull/24120),
[#24938](https://github.com/horizon-rust/horizon/pull/24938)
and [#25368](https://github.com/horizon-rust/horizon/pull/25368).

The item ledger adapts Horizon's dedicated-server integration from
[#21588](https://github.com/horizon-rust/horizon/pull/21588) through
[#21614](https://github.com/horizon-rust/horizon/pull/21614), including subsequent fixes
for saved item counts and the checkpoint writer
([#22143](https://github.com/horizon-rust/horizon/pull/22143),
[#24895](https://github.com/horizon-rust/horizon/pull/24895),
[#24966](https://github.com/horizon-rust/horizon/pull/24966),
[#25363](https://github.com/horizon-rust/horizon/pull/25363)).
Tick changes adapt [#23351](https://github.com/horizon-rust/horizon/pull/23351),
[#23770](https://github.com/horizon-rust/horizon/pull/23770) and
[#23819](https://github.com/horizon-rust/horizon/pull/23819) to Siderite's 26.3 server.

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
