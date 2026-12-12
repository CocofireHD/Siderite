//! `handlePlayerPositionChange`'s moved-too-quickly check collapses a batch
//! of more than five packets to one, as vanilla does at a nominal tick
//! rate. A lagged server tick (chunk generation on a Raspberry Pi) batches
//! several client ticks into one pass instead: the batch is credited with
//! the nominal ticks the elapsed server tick spanned, so a fast flyer is
//! not teleported back every burst, while a burst inside one tick still
//! counts once.
use super::*;

#[test]
fn a_lagged_tick_batch_does_not_teleport_a_fast_flyer_back() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.local/horizon-client")
        .join(horizon_core::VANILLA_VERSION);
    if !root.join("cached-collision.nbt").exists() {
        return; // CI has no vanilla data.
    }
    let assets = crate::assets::Assets::load(&root).unwrap();
    let registry = assets.registry;
    let collision = crate::collisions::load(&root, registry).unwrap();
    let air = registry.default_state("minecraft:air").unwrap();
    let mut world = World::new(air, 0);
    let mut chunk = crate::chunk::Chunk::empty(0, 0);
    chunk.lit = true;
    world.chunks.insert((0, 0), std::sync::Arc::new(chunk));
    let border = crate::worldborder::WorldBorder::default();
    let mut next_entity = 2;
    let ctx = TickCtx {
        sea_level: 63,
        world: &mut world,
        entities: &[],
        next_entity: &mut next_entity,
        spawn: [0.5, 64.0, 0.5],
        spawn_angle: [0.0; 2],
        spawn_dimension: "minecraft:overworld",
        difficulty: 2,
        difficulty_locked: false,
        clock_rate: 1.0,
        tick_rate: 20.0,
        tick_frozen: false,
        tick_steps: Default::default(),
        collision: Some(&collision),
        border: &border,
        streaming: None,
    };
    // Six moves of 2.5 blocks in one processing pass: 15 blocks from the
    // tick's first good position, past one tick's 10-block limit but well
    // inside six ticks' worth.
    let run = |credit: i32| {
        let (mut hub, _rx) = hub_with_a_guest();
        hub.move_credit = credit;
        hub.guests.update(0, |g| {
            g.position = [0.5, 64.0, 0.5];
            g.first_good = [0.5, 64.0, 0.5];
            g.received_moves = 0;
            g.known_moves = 0;
            g.sent_chunks.insert((0, 0));
        });
        let mut events = Vec::new();
        for i in 1..=6 {
            hub.position_change(
                0,
                [0.5 + 2.5 * i as f64, 64.0, 0.5],
                (0.0, 0.0),
                0,
                (true, true),
                Hearing::Heard,
                &ctx,
                &mut events,
            );
        }
        let too_quickly = events
            .iter()
            .any(|e| matches!(e, HostEvent::Warn(line) if line.contains("moved too quickly")));
        (hub.guests[0].position, too_quickly)
    };
    // One tick's credit: the sixth packet is too quickly, sent back to the fifth move.
    assert_eq!(run(1), ([13.0, 64.0, 0.5], true));
    // A six-tick lagged batch: the whole flight stands.
    assert_eq!(run(6), ([15.5, 64.0, 0.5], false));
}
