//! `/tps` and `/tpsbar`, Purpur's server-health pair on Horizon's own
//! always-on server commands (registered in `session_tree`, outside the
//! vanilla parity dispatcher).
//!
//! `/tps` reports the tick trend `/tick query` cannot: TPS over the last
//! 1, 5 and 15 minutes (the clock's tick-end stamps, `FixedStep`) and the
//! MSPT average and percentiles over the last 100 recorded ticks. `/tpsbar`
//! toggles a per-player boss bar with the 1-minute TPS, the MSPT average
//! and the viewer's ping; the bar itself is published with the other boss
//! bars (`interface/bossbars.rs`) and is a session toggle only.
use super::{Game, R, Target};
use horizon_client::{
    clock::{mspt_color, tps_color},
    command::Context,
    text::Text,
};
use horizon_core::java_number::format_fixed;

/// A TPS value at two decimals (`String.format(Locale.ROOT, "%.2f")`).
fn tps_text(tps: f64) -> Text {
    Text::colored(format_fixed(tps, 2), tps_color(tps))
}

/// An MSPT value at two decimals with its unit (`12.34 ms`).
fn mspt_text(mspt_ms: f64, budget_ms: f64) -> Text {
    Text::colored(
        format!("{} ms", format_fixed(mspt_ms, 2)),
        mspt_color(mspt_ms, budget_ms),
    )
}

impl Game<'_> {
    /// `/tps`: the 1/5/15-minute TPS trend and the last-100 MSPT percentiles.
    /// Like `TickCommand.tickQuery`, sent to the source only.
    pub(super) fn cmd_tps(&mut self) -> R<i32> {
        let budget_ms = self.clock.tick_duration().as_secs_f64() * 1_000.0;
        let [one, five, fifteen] = self.clock.tps_averages();
        // Fallbacks beside every key: a client without Horizon's strings
        // (vanilla, or a build whose en_us lacks the entry) reads English
        // instead of the raw key.
        self.feedback_unbroadcast(Text::translate_with_fallback(
            "horizon.command.tps.tps",
            "TPS from last 1m, 5m, 15m: %s, %s, %s",
            &[tps_text(one), tps_text(five), tps_text(fifteen)],
        ));
        let millis = |nanos: u64| nanos as f64 / 1_000_000.0;
        let mut samples = self.clock.recent_tick_times();
        samples.sort_unstable();
        let at = |q: f32| {
            samples
                .get(((samples.len() as f32 * q) as usize).min(samples.len().saturating_sub(1)))
                .copied()
                .unwrap_or(0)
        };
        let average = millis(self.clock.average_nanos());
        self.feedback_unbroadcast(Text::translate_with_fallback(
            "horizon.command.tps.mspt",
            "MSPT: average %s, p50 %s, p95 %s, p99 %s",
            &[
                mspt_text(average, budget_ms),
                mspt_text(millis(at(0.5)), budget_ms),
                mspt_text(millis(at(0.95)), budget_ms),
                mspt_text(millis(at(0.99)), budget_ms),
            ],
        ));
        Ok(1)
    }

    /// `/tpsbar [targets]`: toggle the TPS boss bar. Without targets it
    /// toggles the source player's own bar (`getPlayerOrException`, so the
    /// console needs one); with targets it toggles each of theirs (the
    /// tree asks for `/tick`'s permission to run it that way).
    pub(super) fn cmd_tpsbar(&mut self, ctx: &Context) -> R<i32> {
        let targets = if ctx.get("targets").is_some() {
            self.entities(ctx, "targets", true)?
        } else {
            vec![self.implied(true)?]
        };
        let mut states = Vec::new();
        for target in targets {
            let Some(uuid) = self.tps_bar_viewer(target) else {
                continue;
            };
            states.push(self.bosses.toggle_tps_bar(uuid));
        }
        // Show or take the bar now, not a tick later; the once-a-second
        // refresh inside publishing holds it after that.
        self.publish_boss_bars();
        if states.len() == 1 {
            let (key, fallback) = if states[0] {
                ("horizon.tpsbar.on", "TPS bar on")
            } else {
                ("horizon.tpsbar.off", "TPS bar off")
            };
            self.feedback(Text::translate_with_fallback(key, fallback, &[]));
        } else if !states.is_empty() {
            self.feedback(Text::translate_with_fallback(
                "horizon.tpsbar.toggled",
                "Toggled the TPS bar for %s players",
                &[Text::literal(states.len().to_string())],
            ));
        }
        Ok(states.len() as i32)
    }

    /// The boss-bar viewer UUID a player target toggles: the guest whose
    /// turn it is, else the player in place (as `target_by_uuid` resolves
    /// the player in place), else a guest by connection.
    fn tps_bar_viewer(&self, target: Target) -> Option<u128> {
        match target {
            Target::Player => {
                if let Some(uuid) = self.lan_acting_uuid {
                    Some(uuid)
                } else if let Some(ints) = self.level.player_uuid {
                    Some(horizon_client::lan::playerdata::ints_uuid(ints))
                } else {
                    Some(horizon_client::lan::playerdata::ints_uuid(
                        self.acting_uuid(),
                    ))
                }
            }
            Target::Guest(conn) => self.command_guest(conn).map(|g| g.uuid),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "tps_tests.rs"]
mod tests;
