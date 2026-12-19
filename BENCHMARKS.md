# Benchmarks

## 1,000 bots on Windows 11

All 1,000 bots joined on their first attempt and stayed online for 90 seconds.
The updated server processed **3.85 ticks/s**, up from **1.50**. Every tick still
exceeded the 50 ms budget for 20 TPS. A lobby that accepts 1,000 connections
at this speed would lag heavily during play.

| Build | Online | Ticks | Seconds | TPS | Mean ms | Slowest 1% mean ms | Max ms | Over 50 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `470fd1c4e2` | 990 | 135 | 90.043 | 1.50 | 666.5 | 860.4 | 868.4 | 135 |
| `093ca0825e` | 1,000 | 347 | 90.060 | 3.85 | 258.8 | 401.3 | 425.3 | 347 |

The [profile totals](launch/1000-bots.csv) give TPS as tick count divided by capture
duration. Mean tick time uses the profiler's per-second readings. The slowest 1%
column averages the longest ticks in that fraction of the capture. All 89 server
samples and 90 bot reports agreed on the online count for each build. During
[ramp-up](launch/1000-bots-ramp.csv) each query covered the previous 100 ticks,
so adjacent samples can overlap and include lower bot counts.

Multiplayer processing fell from 534.3 to 134.8 ms per tick. Guest updates
took 40.5 ms and the locator bar took 30.3 ms inside that total. Mob simulation
took another 46.6 ms. Median join time fell from 339 to 172 ms.

**Movement still needs work.** Over the whole run, 65 exploration bots reported
48,339 position corrections, up from 18,732 for 64 bots on the baseline. Walking
and idle bots reported none. Both runs had zero duplicate chunk sends. These
network counts do not test duplicated items.

The two runs shown took place on 19 December 2026 on the same Ryzen 5 7600X with 32 GB RAM.
The load generator shared the PC with the server. Each run started in a fresh
creative world with seed 12345, view and simulation distances of 10 chunks, parallel
ticking and parallel mob spawning. The 600 walkers, 200 explorers (4 blocks/s)
and 200 idle bots used one spawn. Four bots attempted to join each second for
250 seconds. The profiler started after another 20 seconds of warmup. The benchmark
used the normal anticheat and left optional item tracking off. The baseline used
the same 1,000 slots set manually in the test harness. During both ramps we also
queried tick times about every 10 seconds.

A separate run of the updated engine with `--bots 240` and the same settings
held all 240 connections. It completed 1,678 ticks in 90.067 seconds (**18.63 TPS**).
The profiler reported 50.2 ms on average, 84.1 ms at worst and 752 ticks over
50 ms. The rolling tick queries estimated 20 TPS. The benchmark now uses the
profiler's elapsed time and tick count for `tps` when the capture covers the
whole measurement. It preserves the rolling estimate in `tps_estimate`.

To repeat the stress test, follow the [PowerShell setup](#repeat-from-the-project-root-in-powershell)
below, including the profiler build, then run this command. The direct engine
benchmark sets its own player limit in the temporary loopback world.

```powershell
python tools/server_bench.py --servers horizon --engine-resources .local/horizon-client/26.3 --bots 1000 --behaviour mixed --explore-speed 4 --join-every 0.25 --warmup 20 --seconds 90 --seed 12345 --profile=--no-samples --out .local/profile-1000.json
$capture = (Get-Content .local/profile-1000.json -Raw | ConvertFrom-Json).runs[0].profile
& .\target\fast\horizon-perf.exe summary $capture
& .\target\fast\horizon-perf.exe query ticks --from 0 --worst 1 $capture
& .\target\fast\horizon-perf.exe query meta $capture
```

## 50 bots on Windows 11

[![Tick times for three updated runs with 50 bots](launch/siderite-benchmark.png)](launch/50-bots.csv)

The three latest runs averaged **16.9 ms per tick**, down from **19.6 ms** on the
previous build. All 50 bots joined each run. The server has 50 ms per tick to sustain
20 ticks per second. The chart plots the eight 100-tick averages from each latest run.

### Short runs with 50 bots

| Build and run | Mean ms | P95 ms | P99 ms | Mean RSS, MB | Unique chunks/s | Pullbacks | Flags |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Before 1 | 19.00 | 27.19 | 33.29 | 848 | 109.3 | 0 | 26,355 |
| Updated 1 | 17.19 | 24.94 | 30.64 | 855 | 109.3 | 0 | 27,673 |
| Before 2 | 18.50 | 28.32 | 36.65 | 853 | 109.5 | 0 | 27,067 |
| Updated 2 | 24.95 | 43.85 | 57.70 | 855 | 109.5 | 0 | 27,208 |
| Updated 3 | 16.74 | 22.95 | 29.69 | 860 | 108.9 | 0 | 22,323 |
| Before 3 | 17.19 | 24.02 | 29.21 | 853 | 109.3 | 0 | 27,666 |
| Fixed 1 | 17.89 | 25.09 | 36.79 | 852 | 109.5 | 0 | 25,411 |
| Fixed 2 | 16.26 | 22.49 | 27.55 | 845 | 109.5 | 0 | 27,752 |
| Fixed 3 | 16.43 | 22.71 | 28.18 | 850 | 109.5 | 0 | 27,798 |

The highest sampled P99 fell from **88.6 ms to 50.9 ms**. The first fixed run still
had one P99 above the tick budget. The highest 100-tick mean fell from 42.7 to
21.2 ms. All nine short runs had zero duplicate chunk sends and zero pullbacks.

The tick columns average eight reports from the server's `tick query` command per run.
Each report covers the last 100 ticks, with samples about five seconds apart. [Raw timing samples](launch/50-bots.csv)
are listed in observation order. Unique chunks/s counts chunks the bots had never seen.
RSS is the engine's working set. The creative bots send synthetic movement that trips
prediction checks. The flags column counts all anticheat records. The engine used its
normal checks throughout.

On 19 December 2026 the builds ran on a Ryzen 5 7600X with 32 GB RAM. The baseline was
`f8f305cfde`. The updated build adds Siderite changes through `d0078d58ea` and the
[server backports](CHANGELOG.md#unreleased). The fixed build is `949aea46dc`. All builds used the Rust `fast` profile with
parallel ticking and parallel mob spawning. View and simulation distances were 10 chunks.
Bots joined 250 ms apart and mixed walking, exploring at four blocks per second and idling.
The measurement lasted 36 seconds after join time and 20 seconds of warmup, with seed 12345.

These short local runs describe one machine and one workload. They cannot establish
a player limit or predict how farms, redstone, plugins or Internet latency affect a server.

### Longer profile with 50 bots

The profiler counted every tick during a separate 90-second measurement on each build.
[Profile totals](launch/50-bots-profiles.csv) include all 1,800 ticks per run.
Both used the same seed, warmup and bot mix as the short runs. The ledger was off
by default in the bot runs.

| Build | TPS | Mean ms | Longest tick, ms | Ticks over 50 ms | Pullbacks | Bots affected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Updated | 20.0 | 23.5 | 318.1 | 14 / 1,800 | 1,837 | 2 |
| Fixed | 20.0 | 22.8 | 47.6 | 0 / 1,800 | 1,842 | 2 |

The earlier 318.1 ms tick consumed 41.0 ms of server-thread CPU. Elapsed time in
multiplayer processing included about 190 ms of waiting. The fresh run stayed
within budget. One profile per build cannot separate changes in CPU scheduling
from the effect of skipping work in the engine.

Two of the ten exploration bots, Bot1 and Bot26, accounted for every pullback in
both profiles. No walking or idle bots were pulled back. Both runs reported zero
`moved wrongly` and `moved too quickly` events. Repeated corrections on these
routes remain unresolved.

### Item ledger costs

On the fixed build, each row measures 8,000 chest clicks in the multiplayer handler.
The middle row exercises tracking with an empty receiver. The last row uses the real
ledger. Times are microseconds per click.

| Tracking | Median | P95 | P99 |
| --- | ---: | ---: | ---: |
| Off | 11.0 | 11.3 | 15.2 |
| Empty receiver | 17.7 | 27.1 | 30.9 |
| Ledger | 42.4 | 50.2 | 56.9 |

The separate 54-slot ledger benchmark timed 20,000 swaps after 1,000 warmup swaps.
It measured 10.9 microseconds at the median, 11.3 at P95 and 14.0 at P99.
These tests measure individual operations. A world checkpoint has different costs.

### Chunk queue timing

In an isolated test, removing 32 entries near the front of a 3,400-entry queue took
0.50 µs with batch compaction and 5.71 µs with repeated removal. Each sample reset
the queue and removed positions 0, 2, …, 62. The test checked identical remaining
entries in order. These are medians of 11 samples of 20,000 iterations each with
Rust optimizations enabled. This measures a single operation outside the server.

### Repeat from the project root in PowerShell

Use your own prepared 26.3 resources and Python with `psutil` for Windows memory and CPU
figures. The benchmark runs the engine directly in a fresh, offline loopback world.
The test harness writes `eula.txt` in its test folder, so run it only if you accept the Minecraft EULA.

```powershell
cargo build --locked --profile fast --no-default-features -p horizon-game --bin horizon-client -p horizon-bots --bin horizon-bots --features horizon-game/upstream-parallel-mobs
$env:HORIZON_BENCH_BIN = (Resolve-Path ./target/fast).Path
$env:HORIZON_PARALLEL_TICK = '1'
python tools/server_bench.py --servers horizon --engine-resources .local/horizon-client/26.3 --bots 50 --behaviour mixed --explore-speed 4 --join-every 0.25 --warmup 20 --seconds 36 --seed 12345
```

For the longer capture, build the profiler and use the same server settings.

```powershell
cargo build --locked --profile fast -p horizon-perf --bin horizon-perf
python tools/server_bench.py --servers horizon --engine-resources .local/horizon-client/26.3 --bots 50 --behaviour mixed --explore-speed 4 --join-every 0.25 --warmup 20 --seconds 90 --seed 12345 --profile=--no-samples --out .local/profile-run.json
$capture = (Get-Content .local/profile-run.json -Raw | ConvertFrom-Json).runs[0].profile
& .\target\fast\horizon-perf.exe summary $capture
```

Run the ledger measurements on their own with the same build profile.

```powershell
cargo test --locked --profile fast -p horizon-antidupe --lib chest_transaction_latency -- --ignored --nocapture
cargo test --locked --profile fast --no-default-features -p horizon-client-lib --lib provenance_click_bench -- --ignored --nocapture
```

To compare builds, point `HORIZON_BENCH_BIN` at each build's binary directory and
use the same benchmark script for both. Repeat three times for each build. The older measurements below used different
builds and scenarios.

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
