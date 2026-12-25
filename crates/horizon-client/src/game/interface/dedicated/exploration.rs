//! Loopback benchmark diagnostics. Count terrain on admission and movement on
//! the authoritative server. Packet counts include re-sends and rejected moves.
use super::{Duration, Game, Instant};
use std::collections::{HashMap, HashSet};

pub(super) struct Window {
    start: Instant,
    columns: u64,
    positions: HashMap<u32, [f64; 2]>,
    nearby: HashSet<u32>,
    east: HashMap<u32, u32>,
    east_this_window: HashSet<u32>,
    peak_waiting: usize,
}

fn positions<'a>(game: &'a Game<'_>) -> impl Iterator<Item = (u32, [f64; 2])> + 'a {
    game.lan.iter().flat_map(|host| {
        host.hub.guests.iter().filter_map(|g| {
            (g.placed && g.participates_online() && host.hub.here(g))
                .then_some((g.conn, [g.position[0], g.position[2]]))
        })
    })
}

impl Window {
    pub(super) fn start(game: &mut Game<'_>) -> Self {
        game.streaming
            .audit_new_columns
            .get_or_insert_default()
            .clear();
        Self {
            start: Instant::now(),
            columns: game.streaming.new_columns_total,
            positions: positions(game).collect(),
            nearby: HashSet::new(),
            east: HashMap::new(),
            east_this_window: HashSet::new(),
            peak_waiting: 0,
        }
    }

    pub(super) fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    pub(super) fn restart(&mut self, game: &mut Game<'_>) {
        let east = std::mem::take(&mut self.east);
        *self = Self::start(game);
        self.east = east;
    }

    /// Match fresh columns to the FULL squares at the end of the admission tick
    /// (see lan_update_streaming). Overlapping areas can share a column. This
    /// measures coverage, not which player first queued the generation job.
    pub(super) fn observe(&mut self, game: &mut Game<'_>) {
        self.peak_waiting = self.peak_waiting.max(game.streaming.waiting_columns());
        let Some(columns) = game.streaming.audit_new_columns.as_mut() else {
            return;
        };
        if !columns.is_empty()
            && let Some(host) = &game.lan
        {
            let radius = (host.hub.config.view_distance + 2) as u32;
            for g in &host.hub.guests {
                if !g.placed || !g.participates_online() || !host.hub.here(g) || g.spectator() {
                    continue;
                }
                let center = g.chunk();
                if !self.nearby.contains(&g.conn) && overlaps(center, radius, columns) {
                    self.nearby.insert(g.conn);
                }
                // A stricter diagnostic for the eastbound line: only newly
                // admitted columns directly ahead in the player's own row.
                let n = east_of(center, radius, columns);
                if n != 0 {
                    self.east_this_window.insert(g.conn);
                    *self.east.entry(g.conn).or_default() += n;
                }
            }
        }
        columns.clear();
    }

    pub(super) fn emit(&self, game: &Game<'_>) {
        let mut moved = 0;
        let mut generating = 0;
        let mut east = 0;
        let mut min_east = u32::MAX;
        let mut crossed = 0;
        let mut online = 0;
        let mut blocks = 0.0;
        let chunk = |p: [f64; 2]| p.map(|v| (v.floor() as i32) >> 4);
        for (conn, pos) in positions(game) {
            online += 1;
            min_east = min_east.min(self.east.get(&conn).copied().unwrap_or_default());
            if let Some(&prev) = self.positions.get(&conn) {
                let distance = (pos[0] - prev[0]).hypot(pos[1] - prev[1]);
                moved += i32::from(distance >= 1.0);
                generating += i32::from(distance >= 1.0 && self.nearby.contains(&conn));
                east += i32::from(pos[0] - prev[0] >= 1.0 && self.east_this_window.contains(&conn));
                crossed += i32::from(chunk(prev) != chunk(pos));
                blocks += distance;
            }
        }
        let row = serde_json::json!({
            "ms": self.elapsed().as_millis(),
            "new_columns": game.streaming.new_columns_total.saturating_sub(self.columns),
            "peak_waiting_columns": self.peak_waiting,
            "online": online, "moved": moved, "crossed": crossed, "blocks": blocks,
            "generating": generating, "east": east,
            "min_east_total": if online == 0 { 0 } else { min_east }
        });
        eprintln!("HORIZON_BENCH_EXPLORATION {row}");
    }
}

fn overlaps((x, z): (i32, i32), radius: u32, columns: &[(i32, i32)]) -> bool {
    columns
        .iter()
        .any(|&(a, b)| a.abs_diff(x) <= radius && b.abs_diff(z) <= radius)
}

fn east_of((x, z): (i32, i32), radius: u32, columns: &[(i32, i32)]) -> u32 {
    columns
        .iter()
        .filter(|&&(a, b)| b == z && a > x && a.abs_diff(x) <= radius)
        .count() as u32
}

#[test]
fn fresh_terrain_counts_for_each_overlapping_ticket_but_not_its_neighbours() {
    let columns = [(-12, 12), (100, 100)];
    assert!(overlaps((0, 0), 12, &columns));
    assert!(overlaps((-24, 24), 12, &columns));
    assert!(!overlaps((1, 0), 12, &columns));
    assert!(!overlaps((0, -1), 12, &columns));
    assert_eq!(east_of((-24, 12), 12, &columns), 1);
    assert_eq!(east_of((-24, 13), 12, &columns), 0);
    assert_eq!(east_of((-12, 12), 12, &columns), 0);
    assert_eq!(east_of((-25, 12), 12, &columns), 0);
}
