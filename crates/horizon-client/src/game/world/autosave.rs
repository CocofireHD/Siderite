//! The world's save on a timer (`MinecraftServer.computeNextAutosaveInterval`,
//! `onTickRateChanged`), the players' autosaves, and the world's metadata (level.dat).
use super::*;

impl Game<'_> {
    pub(super) fn admit_entity_save() -> Result<()> {
        if !horizon_client::join_seq::visibility::passes_settled() {
            return Err("entity pass is lifted".into());
        }
        Ok(())
    }

    pub(super) fn save_game(&mut self) -> Result<()> {
        self.save_game_with(true)
    }

    /// `MinecraftServer.computeNextAutosaveInterval`: three hundred seconds
    /// of ticks at the rate the server runs at now - its measured rate while
    /// a `/tick sprint` runs - never fewer than a hundred.
    pub(super) fn next_autosave_interval(&self) -> i64 {
        let rate = if self.clock.sprinting() {
            1.0e9 / (self.clock.average_nanos() + 1) as f32
        } else {
            self.clock.rate()
        };
        autosave_interval(rate)
    }

    /// `MinecraftServer.onTickRateChanged`: mods hear of it, then a rate that
    /// asks for a shorter wait than the one already running shortens it.
    pub(super) fn on_tick_rate_changed(&mut self) {
        self.native_server_tick_rate_changed();
        let interval = self.next_autosave_interval();
        if interval < self.ticks_until_autosave {
            self.ticks_until_autosave = interval;
        }
    }

    pub(super) fn finish_player_autosaves(&mut self, wait: bool) -> Result<bool> {
        let saved = self.player_autosaves.completed(wait);
        if !saved.is_empty() {
            let directory = horizon_client::lan::playerdata::directory(&self.world_root);
            for player in saved {
                self.native_player_save_to_file(player.uuid, &player.name, &directory);
            }
        }
        let finished = self.player_autosaves.writes_finished()?;
        if finished && self.submitted_provenance_saves != 0 {
            let count = std::mem::take(&mut self.submitted_provenance_saves);
            self.publish_provenance_census(
                horizon_core::provenance::Pass::Save,
                &self.pending_provenance_saves[..count],
            );
            self.pending_provenance_saves.drain(..count);
            if let Some(sink) = self.lan.as_ref().and_then(|host| host.hub.provenance()) {
                sink.flush(horizon_core::provenance::Flush::Save);
            }
        }
        Ok(finished)
    }

    pub(super) fn save_game_metadata(&mut self) -> Result<()> {
        self.save_maps();
        self.save_random_sequences();
        self.save_fight();
        self.save_wandering_trader();
        self.save_portal_arrivals();
        if !self.keep_owner_files {
            self.save_stats();
            self.save_advancements();
        }
        self.save_scoreboard();
        self.save_bossbars();
        self.save_schedule();
        self.save_warden_tracker();
        self.sync_level();
        // Level::write can synchronously replace the integrated owner file.
        let _ = self.finish_player_autosaves(true);
        // A stop's player phase saved the owner before the world, or could not
        // (`save_leaving_guests`): level.dat keeps that, and no player file follows it. An
        // owner a panic displaced is unplaced, which `store_owner` skips, and `keep_owner_files`
        // keeps their files.
        let owner_saved = self
            .lan
            .as_ref()
            .and_then(|host| host.owner.as_ref())
            .is_some_and(|o| self.stop_save(o.uuid) != super::lan::StopSave::Unsaved);
        let stored_owner = if owner_saved {
            None
        } else {
            self.store_owner()
        };
        if self.keep_owner_files || owner_saved {
            // Crash teardown: `sync_level` filled the player from whatever is in place, not
            // from the owner's last consistent state.
            self.level.write_keeping_player(&self.world_root)?;
        } else {
            write_level_for_role(
                &mut self.level,
                &self.world_root,
                self.options.execution_role,
            )?;
        }
        // PlayerEvent.SaveToFile for the owner, once level.dat is written.
        if let Some((uuid, name)) = stored_owner {
            let directory = horizon_client::lan::playerdata::directory(&self.world_root);
            self.native_player_save_to_file(uuid, &name, &directory);
        }
        // PlayerList.saveAll: every placed player saves with the server, to
        // their own file (`PlayerDataStorage.save`); the owner is also in the
        // file level.dat names, which is the one it loads from
        // (`playerdata::load_owner`).
        // A stop saved its players before the world and writes none after it.
        if self.options.execution_role == execution_role::ExecutionRole::DedicatedServer
            && self.stop_players.is_none()
            && let Some(host) = self.lan.as_mut()
        {
            // The vehicle tree goes into a player's file when they leave
            // (`take_parent_vehicle`); here it stays in the chunk saves.
            use horizon_core::provenance::{Pass, Place};
            let tick = host.hub.ticks;
            let max_stack = |stack: &ItemStack| stack.max_stack_size(world_items!(self));
            let (guests, mut provenance) = host.hub.provenance_parts();
            // With provenance the files are written to the disk all at once below, and each seal
            // observed once its file is there: the same view, in the same tick.
            let mut sealed = Vec::new();
            guests.update_all(|g| {
                if g.placed {
                    // Read-only fixture input, correlated with the real save receipt.
                    // Keep this identical on the untouched/fixed selector builds.
                    if std::env::var_os("HORIZON_DEV_ADVANCEMENT_SELECTOR_AUDIT").is_some() {
                        eprintln!(
                            "advancement selector model raw: {}",
                            serde_json::json!({"conn":g.conn,"name":g.name,
                                "uuid":horizon_protocol::crypto::uuid_string(g.uuid),
                                "game_time":self.world.game_time,
                                "progress":g.advancements.to_json(&self.adv.tree, horizon_world::WORLD_DATA_VERSION)})
                        );
                    }
                    if let Some(provenance) = provenance.as_deref_mut() {
                        let mut view = provenance.census_view(&max_stack);
                        view.player(g, true, false);
                        view.saved_vehicle(g);
                        sealed.push((g.conn, view.finish()));
                    } else {
                        self.player_autosaves.enqueue(g, &self.world_root);
                    }
                }
            });
            if let Some(provenance) = provenance {
                let players: Vec<_> = (sealed.into_iter())
                    .filter_map(|(conn, held)| {
                        guests.iter().find(|g| g.conn == conn).map(|g| (g, held))
                    })
                    .collect();
                self.player_autosaves.save_disk_sealed(
                    players,
                    &self.world_root,
                    |player, held| {
                        provenance.census(tick, Pass::Save, Place::Player(player.uuid), &held)
                    },
                );
            }
        }
        if self.options.execution_role == execution_role::ExecutionRole::DedicatedServer
            && let Some(host) = self.lan.as_ref()
        {
            self.save_connected_guest_statistics(host);
            self.save_connected_guest_advancements(host);
        }
        self.save_world_state();
        self.message = Some(("Saved the game".into(), Instant::now()));
        Ok(())
    }

    /// The autosave doesn't `wait` for the chunks to be on disk: every
    /// generated chunk is saved, hundreds at a time, encoded and written on
    /// the region writer meanwhile.
    pub(super) fn save_game_with(&mut self, wait: bool) -> Result<()> {
        if self.remote.is_some() {
            return Ok(());
        }
        self.admit_level_save()?;
        // `DedicatedServer.saveAllChunks` tells the management protocol's clients when a save starts and when
        // it ends without failing, for every save: the command, the autosave, the pause.
        let dedicated = self.is_dedicated_server();
        if dedicated {
            dedicated::events::record_server("saving", serde_json::json!({}));
        }
        // The chunk bytes are written first, as vanilla does. Keep their ledger seals pending
        // until save_game_metadata has durably written the matching player files, so a crash in
        // between cannot make an older player file look authoritative without an alert.
        self.save_level_pass(wait, wait, None, false)?;
        self.save_parked_levels(wait, false)?;
        self.save_game_metadata()?;
        self.submitted_provenance_saves = self.pending_provenance_saves.len();
        self.finish_player_autosaves(wait)?;
        self.native_world_saved(wait);
        if dedicated {
            dedicated::events::record_server("saved", serde_json::json!({}));
        }
        Ok(())
    }

    /// One bounded pass of the autosave: up to [`AUTOSAVE_PASS_CHUNKS`] modified
    /// chunks a tick, the drain running on the ticks that follow while
    /// `ticks_until_autosave` stays at zero. The drain's last pass sweeps every
    /// resident chunk's entities and then takes the parked levels, the
    /// metadata and the players' autosaves, as one autosave always did.
    /// Vanilla queues its own autosave to the IO workers and never holds a
    /// tick for it; this keeps the tick's own work bounded instead, so a big
    /// world saving under load costs milliseconds a tick rather than one
    /// long stall.
    pub(super) fn save_game_pass(&mut self) -> Result<bool> {
        if self.remote.is_some() {
            return Ok(true);
        }
        self.admit_level_save()?;
        let first = self.ticks_until_autosave == 0;
        if first && self.is_dedicated_server() {
            dedicated::events::record_server("saving", serde_json::json!({}));
        }
        let dirty = self.world.modified.len();
        let growth = if first {
            0
        } else {
            dirty.saturating_sub(self.autosave_remaining)
        };
        let cap = autosave_batch_limit(self.save.active_chunk_writes(), growth);
        let more = self.save_level_capped(cap)?;
        self.autosave_remaining = self.world.modified.len();
        if more {
            return Ok(false);
        }
        self.save_parked_levels(false, false)?;
        self.save_game_metadata()?;
        self.submitted_provenance_saves = self.pending_provenance_saves.len();
        self.finish_player_autosaves(false)?;
        self.native_world_saved(false);
        if self.is_dedicated_server() {
            dedicated::events::record_server("saved", serde_json::json!({}));
        }
        Ok(true)
    }
}

/// Hard ceiling for a pass even when more chunks change than can be written.
const AUTOSAVE_PASS_CHUNKS: usize = 2048;

/// Leave a quarter of the queue for unloads. A batch that fills it blocks
/// the next ordinary save on the writer. On a busy world, also cover the
/// new dirt since the last pass so this drain can still reach the player
/// and entity sweep while players are exploring.
fn autosave_batch_limit(queued: usize, growth: usize) -> usize {
    let capacity = horizon_client::save::MAX_ASYNC_CHUNK_WRITES;
    let reserve = capacity / 4;
    capacity
        .saturating_sub(reserve)
        .saturating_sub(queued)
        .max(growth.saturating_add(reserve))
        .min(AUTOSAVE_PASS_CHUNKS)
}

#[test]
fn autosave_drain_keeps_space_for_unloads_and_finishes_under_sustained_edits() {
    let capacity = horizon_client::save::MAX_ASYNC_CHUNK_WRITES;
    assert!(autosave_batch_limit(60, 0) + 60 < capacity);
    let mut dirty = 8000usize;
    for _ in 0..100 {
        let cap = autosave_batch_limit(80, 600);
        dirty = (dirty + 600).saturating_sub(cap);
        if dirty == 0 {
            break;
        }
    }
    assert_eq!(dirty, 0);
    assert_eq!(autosave_batch_limit(0, usize::MAX), AUTOSAVE_PASS_CHUNKS);
}

impl Game<'_> {
    pub(super) fn admit_level_save(&self) -> Result<()> {
        // A carrier transfer that broke after `prepared` stopped the
        // session (`carrier_stop_session`): its recovery replays the
        // affected regions from the disk state the transfer itself
        // wrote, so no later save — the autosave a later tick would
        // run, or any exit path's — may write over them.
        if self.world.carrier_fences.is_broken() {
            return Err(
                "a carrier transfer did not finish; the world is left for recovery at reopen"
                    .into(),
            );
        }
        Self::admit_entity_save()?;
        Ok(())
    }
}
