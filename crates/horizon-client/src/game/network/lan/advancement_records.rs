use super::*;

/// Write distinct player files concurrently, joining before save callbacks
/// and later logout writes. A duplicate destination also shares its _new
/// file, so keep that batch entirely in the original order.
pub(super) fn write_records<T: Sync>(
    records: &[(std::path::PathBuf, T)],
    write: impl Fn(&std::path::Path, &T) + Sync,
) {
    let save = |part: &[(std::path::PathBuf, T)]| {
        for (path, data) in part {
            write(path, data);
        }
    };
    let mut paths = std::collections::HashSet::new();
    if records.len() < 32
        || horizon_client::parallel::lanes() < 2
        || !records.iter().all(|(path, _)| paths.insert(path))
    {
        save(records);
    } else {
        horizon_client::parallel::par_map(records, 16, |part, _: &mut Vec<()>| save(part));
    }
}

fn write_advancements(path: &std::path::Path, json: &serde_json::Value) {
    if let Err(e) = super::stats::write_player_json(path, json) {
        log::warn!("{e}");
    }
}

#[test]
fn joined_record_writes_save_every_file_and_keep_the_last_duplicate() {
    let dir = tempfile::tempdir().unwrap();
    let mut batch: Vec<_> = (0..64)
        .map(|i| {
            (
                dir.path().join(format!("{i}.json")),
                serde_json::json!({"score": i}),
            )
        })
        .collect();
    let read = |i| {
        let bytes = std::fs::read(dir.path().join(format!("{i}.json"))).unwrap();
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
    };
    write_records(&batch, write_advancements);
    for i in 0..64 {
        assert_eq!(read(i)["score"], i);
    }
    batch.push((batch[0].0.clone(), serde_json::json!({"score": 99})));
    write_records(&batch, write_advancements);
    assert_eq!(read(0)["score"], 99);
}

impl Game<'_> {
    /// `PlayerAdvancements.save`: the existing network player's advancement file.
    pub(in crate::game) fn save_guest_advancements(
        &self,
        host: &LanHost,
        guest: &horizon_client::lan::guest::Guest,
    ) {
        if let Some((path, json)) = self.guest_advancement_record(host, guest) {
            write_advancements(&path, &json);
        }
    }

    pub(in crate::game) fn save_connected_guest_advancements(&self, host: &LanHost) {
        let mut batch = Vec::new();
        for guests in host.hub.guests.chunks(256) {
            batch.clear();
            for guest in guests {
                if host
                    .owner
                    .as_ref()
                    .is_some_and(|owner| owner.uuid == guest.uuid)
                    || !host.play.contains_key(&guest.conn)
                {
                    continue;
                }
                if let Some(record) = self.guest_advancement_record(host, guest) {
                    batch.push(record);
                }
            }
            write_records(&batch, write_advancements);
        }
    }

    fn guest_advancement_record(
        &self,
        host: &LanHost,
        guest: &horizon_client::lan::guest::Guest,
    ) -> Option<(std::path::PathBuf, serde_json::Value)> {
        if !guest.placed
            || guest.released
            || !guest.participates_in_player_simulation()
            || self.adv.tree.list.is_empty()
        {
            return None;
        }
        let uuid = self.records_uuid(host, guest.uuid)?;
        let path = super::stats::player_json(&self.world_root, "advancements", uuid);
        let json = guest
            .advancements
            .to_json(&self.adv.tree, horizon_world::WORLD_DATA_VERSION);
        Some((path, json))
    }
    /// `PlayerAdvancements.save` and `ServerStatsCounter.save` of a network player.
    pub(in crate::game) fn save_guest_records(
        &self,
        host: &LanHost,
        guest: &horizon_client::lan::guest::Guest,
    ) {
        if !guest.placed
            || guest.released
            || !guest.participates_in_player_simulation()
            || self.adv.tree.list.is_empty()
        {
            return;
        }
        let Some(uuid) = self.records_uuid(host, guest.uuid) else {
            return;
        };
        self.save_guest_advancements(host, guest);
        if let Some(play) = host.play.get(&guest.conn) {
            play.stats
                .write(&super::stats::player_json(&self.world_root, "stats", uuid));
        }
    }
}
