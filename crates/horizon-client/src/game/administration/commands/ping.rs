//! `/ping [targets]`, Purpur's ping readout on Horizon's own always-on
//! server commands (registered in `session_tree`, outside the vanilla
//! parity dispatcher), beside `/tps`.
//!
//! Without targets it reports the source player's own ping
//! (`getPlayerOrException`, so the console needs one); with targets it
//! reports each named player's. A guest's ping is the smoothed
//! keep-alive round trip the connection already measures for the tab
//! list (`Guest::latency`); the player in place -- single player, the
//! host of a LAN world -- is in this process and reads 0 ms.
use super::{Game, R, Target};
use horizon_client::{clock::ping_color, command::Context, text::Text};
use std::sync::atomic::Ordering;

impl Game<'_> {
    /// `/ping [targets]`: each target's ping in milliseconds, coloured by
    /// [`ping_color`], sent to the source only.
    pub(super) fn cmd_ping(&mut self, ctx: &Context) -> R<i32> {
        let targeted = ctx.get("target").is_some();
        let targets = if targeted {
            self.entities(ctx, "target", true)?
        } else {
            vec![self.implied(true)?]
        };
        let mut reported = 0;
        for target in targets {
            let Some((name, ping)) = self.ping_of(target) else {
                continue;
            };
            let text = Text::colored(format!("{ping} ms"), ping_color(ping));
            // Fallbacks beside every key: a client without Horizon's
            // strings (vanilla, or a build whose en_us lags the code)
            // reads English instead of the raw key.
            if targeted {
                self.feedback_unbroadcast(Text::translate_with_fallback(
                    "horizon.command.ping.other",
                    "%s's ping is %s",
                    &[Text::literal(name), text],
                ));
            } else {
                self.feedback_unbroadcast(Text::translate_with_fallback(
                    "horizon.command.ping.self",
                    "Your ping is %s",
                    &[text],
                ));
            }
            reported += 1;
        }
        Ok(reported)
    }

    /// A player target's display name and measured ping: a guest's
    /// smoothed keep-alive round trip, or 0 for the player in place in
    /// this process. `Target::Player` while a guest's turn runs the
    /// command is that guest (as `tps_bar_viewer` resolves it).
    fn ping_of(&self, target: Target) -> Option<(String, i32)> {
        match target {
            Target::Guest(conn) => self.command_guest(conn).map(|g| {
                (g.name.clone(), g.latency.load(Ordering::Relaxed))
            }),
            Target::Player => {
                if let Some(uuid) = self.lan_acting_uuid
                    && let Some(g) = self
                        .lan
                        .as_ref()
                        .and_then(|host| host.hub.guests.iter().find(|g| g.uuid == uuid))
                {
                    return Some((g.name.clone(), g.latency.load(Ordering::Relaxed)));
                }
                Some((self.acting_player_name().to_owned(), 0))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "ping_tests.rs"]
mod tests;
