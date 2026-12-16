# Benchmarks

Horizon is designed to be a light dedicated server. This page says what has been measured, how, and
how to reproduce it - and what has **not** been measured here.

## What this fork measured (dev machine, 2026-12-05/07)

One Windows x64 machine: **AMD Ryzen 5 7600X** (6 cores / 12 threads), 31 GB RAM, the stripped
server with prepared 26.3 resources, default view/simulation distance 10, offline mode, with
`horizon-bots` scripted players. 18 samples every 5 s from `horizon-server status --json`:

| Scenario | TPS | MSPT | RAM (RSS) | CPU | World |
| --- | --- | --- | --- | --- | --- |
| Idle, 0 players | 20.0 | 0.1-0.6 ms | ~0.34 GB | ~0 % | world paused when nobody is online |
| 1 bot standing | 20.1 | 11.5 ms avg, 18.1 ms P95 | ~0.57 GB | - | while ~625 chunks loaded |
| **10 bots, mixed, 90 s** | **min 19.96, avg 20.00** | **avg 5.1 ms**, p95 ~6 ms, p99 up to 21 ms in the first burst | **503-649 MB** | ~25 % of one core | ~1,127 chunks, ~425 entities |

The 10-bot run is the meaningful one: TPS never dropped below 19.96 while ten scripted players
walked, explored and idled. The MSPT average includes the first seconds of chunk generation, where
the p99 spike sits; steady-state p99 was 5-10 ms. These are indicative numbers from one machine,
not a lab result - reproduce them with the commands below.

### 2026-12-10: the same run under `HORIZON_PARALLEL_TICK=1`

Same machine, world and settings as the 10-bot run above (`--profile`, 90 s window): MSPT average
**12.7 ms against 11.2 serial**, worst-second P99 46 ms against 23. The knob only turns on the tick's
smaller parallel phases - the natural-spawning lanes sit behind the `upstream-parallel-mobs` build
feature, which the released engine does not build with, so `sn_attempts` stayed on the tick thread
(1.8 ms). What the knob did engage cost more than it saved at ten players. `parallel_tick = false`
stays the right default at this load; measuring the feature-gated lanes needs a separate build.

### 2026-12-10: the End gateway pass skipped while no gateway is resident

`find_end_gateway_portals` swept every item's, mob's, boat's and cart's blocks each tick even in a
world with no End gateway in it. A per-level palette memo (the same `PortalSections` the nether
portal scan keeps) now skips the pass while no resident chunk's palette holds an `end_gateway`, and
re-reads a chunk the moment its blocks change. Two back-to-back 10-bot runs, one binary each
(`horizon-perf diff`):

| Span | before | after | verdict |
| --- | --- | --- | --- |
| `end_gateways` | 0.314 ms/tick | 0.052 ms/tick | **faster, CI [-0.282, -0.247]** |
| MSPT average | 13.1 ms | 12.9 ms | within noise (the 0.27 ms saving is under the run-to-run noise) |

The remaining 0.05 ms is the travellers' arrival pass, which still runs by design. A gateway placed
by a player still works the tick it is placed in (`end_gateway_outside_tests` covers it, daily tier).


### 2026-12-11: scaling on the dev machine and on a Raspberry Pi 5

The synced tree (release build, headless engine `--no-default-features`), seed 12345, view and
simulation distance 10, creative, offline, anticheat off (the bench driver's measuring
default; Siderite ships it on), `mixed` bots at equal-work explore speed (4 blocks/s), bots
joining every 0.5 s, 30 s warm-up and a 60 s measured window per count. The PC runs are
`tools/server_bench.py` on the Ryzen 5 7600X above, server and bots on the same machine;
its `ps`-based RSS/CPU columns read 0 on Windows, so RAM/CPU here are a 2 s PowerShell
sample of the supervisor + engine working sets (CPU as % of one core, server tree only).

| Bots (mixed) | MSPT avg | P50 | P95 | P99 | TPS | Join p50/max | RAM mean | CPU |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | 8.6 ms | 8.3 ms | 12.7 ms | 15.9 ms | 20.0 | 77 / 103 ms | 704 MB | 47 % |
| 25 | 15.2 ms | 14.6 ms | 21.2 ms | 25.2 ms | 20.0 | 75 / 93 ms | 767 MB | 71 % |
| 50 | 22.4 ms | 21.9 ms | 28.6 ms | 33.7 ms | 20.0 | 54 / 108 ms | 878 MB | 101 % |
| 100 | 36.2 ms | 35.4 ms | 45.1 ms | 53.0 ms | 20.0 | 64 / 107 ms | 1 386 MB | 139 % |

Idle on the same machine: a cold first start reaches `Done` in 16.4 s (warm starts in the
bench above: 2.4-2.8 s). An empty ticking server sits at 434 MB and ~5 % of one core
(tick average 0.6 ms). After 60 s with nobody online it pauses itself (`Server empty for
60 seconds, pausing`): RAM stays resident at 438 MB, CPU falls to 0.1-1 % of one core and
the tick average to 0.0-0.2 ms. Marginal RAM is roughly 10 MB per clustered player
(438 MB idle to 1 386 MB at 100 bots).

Two worst cases on the same machine, both generation-bound rather than player-bound:

- **25 explore bots at full speed** (22 blocks/s into fresh terrain) initially read
  204.7 ms / 4.9 TPS; that run is an outlier (the same scenario re-ran at 61-70 ms
  serial, 55 ms with the parallel tick, on an otherwise idle machine - the first run
  coincided with other load on this PC). Even the clean runs are over the 50 ms budget
  while generating ~600 chunks/s, so this is fixed rather than documented away: see
  "Later on 2026-12-11" below. Upstream's Linux pass B measured 329 chunks/s at 56 ms
  on a 5600X, also over budget - Horizon has always spent tick on terrain here where
  vanilla and Paper make players wait instead.
- **25 mixed bots spread over 2000x2000** (90 s warm-up): MSPT average 65.1 ms,
  **15.4 TPS**, against 15.2 ms clustered. Each far-apart player brings a full
  simulation area; with only a 30 s warm-up the same run averaged 149 ms while the
  teleport burst was still generating.

The Pi runs are the same scenario on a Raspberry Pi 5 (8 GB, 4x Cortex-A76 @ 2.4 GHz,
Ubuntu 26.04 desktop with its usual services idle, SD-card storage, Ethernet): an
aarch64 release build cross-compiled with zigbuild, the PC's prepared 26.3 resources
copied over, bots driven from the PC over the LAN, MSPT from the server's own
`tick query` and RSS/CPU from /proc on the Pi.

| Bots (mixed) | Start | MSPT avg | P50 | P95 | P99 | TPS | Join p50/max | RAM mean | CPU |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 (idle, 90 s) | 4.4 s | 0.4 ms | 0.4 ms | 0.5 ms | 2.0 ms | 20.0 | - | 360 MB | 5 % (incl. pre-pause) |
| 10 | 3.7 s | 35.7 ms | 28.6 ms | 72.9 ms | 94.4 ms | 20.0 | 147 / 164 ms | 671 MB | 184 % |
| 25 | 3.7 s | 51.5 ms | 43.1 ms | 105.6 ms | 132.8 ms | 19.4 | 153 / 210 ms | 724 MB | 221 % |

So, for players clustered around one area at view/simulation distance 10: the dev PC
holds 20 TPS to at least the tested 100 bots (50 is comfortable); the Pi 5 holds 20 TPS
on average at 10 bots with frequent >50 ms spikes, and slips just under (19.4 TPS,
P95 over 100 ms) at 25 - playable, but a small real server there wants a lower
view/simulation distance, players kept together, and generated terrain. The configured
cap is separate: `max-players` defaults to 20 (vanilla's default) in
`server.properties` - raise it for more. One wart from these runs: after the 100-bot
PC run the bench's stop left an engine process idle at ~0.5 GB (killed by hand);
the supervisor stop path on Windows is worth a second look.

### Later on 2026-12-11: holding 20 TPS while exploring

A profile of the explore run showed the tick was not generation-bound (workers:
generate 1.9 cores, decorate 0.9, light 0.5; streaming plan/commit ~4 ms/tick) but
simulation-bound over the ~10,000 resident chunks the explorers dragged with them:
`tick_mobs` 21.9 ms (natural spawning attempts 10.7 ms), `tick_blocks` 16.9 ms.
Two changes, both now in the build:

- The `upstream-parallel-mobs` feature (natural-spawning lanes) is built into
  Siderite's engine and `parallel_tick` defaults to true. It did not compile at the
  synced upstream pin (a duplicated `entity_tags` binding in `creatures/prep.rs`,
  fixed here). Spawning dropped to 2.6 ms/tick in the profile; clustered loads also
  improve (mixed 25: 15.2 -> 10.3 ms serial-to-parallel on the fast profile, 50:
  22.4 -> 15.4 ms, 10: 8.6 -> 7.7 ms - the 2026-12-10 note above measured the knob
  without these lanes). Caveat, as upstream documents: mob spawn rolls use
  per-chunk/mob randoms, so a world's mobs differ from a serial vanilla run's.
- Chunk admission is paced by the tick budget on a dedicated server: while the
  rolling tick average is over ~38 ms, only a few generated columns join the
  simulation per tick (more deferred results wait one tick each), uncapped again
  as ticks recover. Players flying into fresh terrain wait for chunks - measured
  waited ticks went 0 -> 84/s - instead of the simulated area growing past budget.

Release build, defaults as shipped (no environment overrides), same explore
scenario: **MSPT average 44.6 ms, P95 54.8 ms, 20 TPS**, 460 chunks/s sent
(395 new/s on the fast profile), against 69.7 ms serial and 55.4 ms
parallel-unpaced. Mixed 25 on the same release build: 13.5 ms average. The Pi
numbers above are the serial build; it would benefit from the same default, at
the cost of helper threads competing with its other services.

Reproduce the PC table with
`py -3 tools/server_bench.py --servers horizon --bots 0,10,25,50,100 --behaviour mixed --explore-speed 4 --join-every 0.5 --warmup 30 --seconds 60`
(the 0-bot run needs a `true` executable on PATH on Windows; idle above was measured
with a standalone run instead). Reports from these runs are in
`.local/server-bench/siderite-*-2026-12-11.json` on the dev machine (not committed).

## What the Horizon project measured

The upstream project publishes its own benchmarks and comparisons against vanilla, Paper and
Fabric + Lithium, with methodology:

- [docs/performance/server-vs-vanilla.md](docs/performance/server-vs-vanilla.md)
- [docs/server.md](docs/server.md) section 9 (how the server benchmark runs and what it checks)
- The project's summary (upstream README, at the pinned history): ~0.7 GB with 1 player and ~1.1 GB
  with 50 players against 3.4-4.5 GB for Java servers with a 4 GB heap; ready in 8-9 s against
  15 s for vanilla and 19-22 s for Paper; 20 TPS at 50 bots.

Those are the Horizon Team's measurements on their machines. This fork has not independently
re-run the full comparison.

## Reproduce

The benchmark driver is `tools/server_bench.py` (Python 3, with the bots from `horizon-bots`):

```sh
cargo build --release -p horizon-bots
python3 tools/server_bench.py --help
```

It records TPS, MSPT, RSS, CPU and chunk figures per run, and `--profile` records a
`horizon-server report` capture as well (`horizon-server report 60` writes
`reports/profile-<time>Z.hzperf`; open it with `horizon-perf`).

For a quick manual check:

```sh
horizon-server start
horizon-bots --server 127.0.0.1:25565 --bots 10 --behaviour mixed --seconds 120 --report -
horizon-server status
horizon-server stop
```

Report your numbers with the machine, the player count and the view/simulation distance, or they
cannot be compared.

## Fast flight: 200 blocks/s at a 32-chunk view

These are test recipes, not measured results. Build `horizon-bots` from the same
source as the driver so the JSON includes flight progress. Run the same driver
and bots against each server build. Use a disposable server, same seed and hardware,
and the prepared resources required by the server.

**Fresh terrain / real view radius 32**:

```sh
python3 tools/server_bench.py --servers horizon --bots 1 --behaviour explore \
  --explore-speed 200 --view-distance 32 --simulation-distance 6 \
  --seed 12345 --warmup 30 --seconds 60 --repeat 3 --out fresh-32.json
```

**Saved terrain / read-only outer view radius 32**: make an offline snapshot
of a pregenerated test world. It must cover the entire flight from spawn plus
a 32-chunk margin. At 200 blocks/s, allow at least 19,000 blocks from spawn for a
30 s warm-up and a 60 s sample, plus any spawn offset or longer test window.
A full disk of this radius is several million chunks; do not generate it just for a
smoke test. Use a short window and a smaller disposable fixture first.
The driver copies the snapshot for each run, so a previous run cannot warm its chunks
by generating or saving them into the fixture. Snapshot runs bind to loopback
and require local bots (the benchmark is unauthenticated). Keep captures outside
the snapshot.

```sh
python3 tools/server_bench.py --servers horizon --bots 1 --behaviour explore \
  --explore-speed 200 --view-distance 10 --simulation-distance 6 --max-view-distance 32 \
  --world-from /path/to/offline/world-snapshot \
  --seed 12345 --warmup 30 --seconds 60 --repeat 3 --out saved-32.json
```

Use the same scenario for each A/B (those two scenarios are different workloads).
A target run should sustain about 200 in `explore_blocks_per_second.min`, deliver
the chunk sampled 32 chunks ahead on nearly every sample (`forward_edge`),
record no pull-backs or chunk-wait ticks in the measurement window, and stay
inside the 50-ms tick budget at p99. The edge check samples one direction, not
every chunk or rendered FPS. The bots send scripted creative movement and the
speed accounts for observed corrections and is omitted if a relocation or an
ambiguous delayed correction crossed the measurement window. Repeat with a real client and the intended
flight mechanics before treating this as a player-facing guarantee. The default
benchmark does not exercise production anticheat; test that separately with the
actual server configuration. No movement or anticheat rules are changed here.
