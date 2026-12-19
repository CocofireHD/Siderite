# Known gaps

What does not work yet, as far as this fork knows. It is not a complete list: the project's own
docs say plainly what they know (`docs/hosting.md`, `docs/api/server.md` "Not there yet",
`docs/parity/`, `docs/rust-parity.md`, `docs/paper-ledger.md`).

## Compatibility

- **Not a Paper/Bukkit server.** Java plugins do not run; Horizon has its own native mod system
  (Rust/WASM) and `docs/paper-ledger.md` maps Paper APIs to it, often as "Partial".
- **You must supply your own Minecraft 26.3 game data** (`horizon-prepare --prepare --server-jar`).
  Nothing of Mojang's is distributed, so this is not a drop-in server jar like Paper.

## Server

- `accept_older_clients` (26.2 clients) is work in progress: the packets that changed between 26.2
  and 26.3 are not all translated yet (#10404 upstream).
- The console cannot send another player to a dimension yet (`execute in ... run tp NAME`).
- No live reload of `server.toml` (some keys apply live through `config set`; the rest at restart).
- The web panel and control API must stay on loopback or a tailnet (no TLS on the panel).
- Vanilla's management protocol and the control API do not cover everything vanilla does; a kick's
  translatable message is sent as its key.
- For these unreleased changes, build from source using the [setup guide](README.md).
  The Docker image also builds locally.

## Gameplay parity (upstream-documented)

- Not implemented: some particles (`docs/rust-parity.md` names those that stay constant). The
  sculk vibration system (sensors, shriekers, catalyst spread), creaking hearts and lightning
  (`tickThunder`) are implemented — the sculk system with its parity harnesses
  (`tools/test_sculk_parity.py` and siblings).
- Missing entities/behaviours: some dispenser items, projectiles/boats/minecarts/spawn eggs are not
  entities, hoppers do not see minecart containers, turtle hatchlings and happy ghastlings are
  reported as block events.
- Explosion details (full-collision exposure only, approximate entity order, some entities not
  pushed).
- Random draws differ from vanilla in a few places (feature placement from a copied level random;
  `parallel_tick` mob spawning uses per-mob randoms).
- Primed TNT and hopper cooldowns are not saved; the world export path has no save transactions.
- Redstone and worldgen divergences are tracked in `docs/parity/redstone-diff.md`,
  `docs/rust-parity.md` and `docs/parity/`.

## Reported by players, not reproduced here

These were reported but could not be reproduced in the stripped build with scripted players; a
repro (client logs, coordinates, steps) is needed before they can be fixed:

- A wall appearing in front of a player flying with an elytra.
- Riptide not launching while touching blocks. The grounded lift now uses collision
  resolution. The original player report still needs exact steps and a location.
- Spears doing no damage to players: the plain spear jab *did* damage scripted players in tests;
  the charged (hold-use) mode is untested.
- Beds bouncing like slime blocks: measured here, a bed bounces lower (its own 0.75 restitution)
  than a slime block (1.0).
- Overworld mobs spawning in the End: End chunks were checked and hold only End biomes, whose spawn
  lists are enderman-only.

Fixed in this fork so far: Breach (armor effectiveness) was never applied when a player hit another
player; it now is, with a regression test.
