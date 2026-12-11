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
