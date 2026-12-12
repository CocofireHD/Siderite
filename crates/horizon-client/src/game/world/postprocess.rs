//! LevelChunk.postProcessGeneration: positions that worldgen marked for
//! postprocessing (aquifer fluids next to open air, features' shape-dependent
//! blocks) are updated once the chunk is live, which starts cave waterfalls
//! and lava falls, raises bubble columns over magma and soul sand and fixes
//! block shapes against their neighbours.
use super::Game;
use horizon_client::{Result, blocks::Fluid};
use horizon_core::position::BlockPos;
use std::sync::Arc;

/// Block.UPDATE_INVISIBLE | UPDATE_KNOWN_SHAPE | UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS.
const POSTPROCESS_FLAGS: i32 = 276;

impl Game<'_> {
    pub(super) fn postprocess_chunks(&mut self) -> Result<()> {
        // Only the columns generation marked (the chunk map's pending set,
        // kept at insert/remove) can have marks: scanning every resident
        // column each tick cost a measurable slice of the tick on a Pi
        // carrying thousands of chunks.
        if !self.world.chunks.has_postprocess_pending() {
            return Ok(());
        }
        let mut ready: Vec<(i32, i32)> = self
            .world
            .chunks
            .postprocess_pending_keys()
            .into_iter()
            .filter(|&key| {
                self.world.chunks.get_chunk(key.0, key.1).is_some_and(|c| c.lit)
                    && self.world.chunks.surrounded(key)
            })
            .collect();
        if ready.is_empty() {
            return Ok(());
        }
        ready.sort_unstable();
        // The ticks the marks schedule go to the chunks' containers, which a
        // chunk that arrived since the last tick doesn't have yet
        // (`LevelChunk.registerTickContainerInLevel` comes before
        // `postProcessGeneration`).
        self.sync_tick_chunks();
        for key in ready {
            let Some(marks) = self.world.chunks.mutate_chunk(key, |chunk| {
                std::mem::take(&mut Arc::make_mut(chunk).postprocess)
            }) else {
                continue;
            };
            self.world.chunks.clear_postprocess_pending(&key);
            self.with_level(|b, level, ticks| {
                for [x, y, z] in marks {
                    let pos = BlockPos::new(x, y, z);
                    let state = level.world.block(x, y, z);
                    let facts = level.facts.get(state);
                    let (fluid, liquid_block) = (
                        facts.fluid != Fluid::None,
                        matches!(&*facts.name, "minecraft:water" | "minecraft:lava"),
                    );
                    if fluid {
                        b.scheduled_fluid_tick(level, ticks, pos);
                    }
                    if liquid_block {
                        // LiquidBlock.tick: bubble columns over soul sand and magma.
                        b.scheduled_block_tick(level, ticks, pos);
                    } else {
                        let updated = b.update_from_neighbour_shapes(level, ticks, pos, state);
                        if updated != state {
                            b.set_block(level, ticks, pos, updated, POSTPROCESS_FLAGS);
                        }
                    }
                }
            });
        }
        self.process_level_events()
    }
}
