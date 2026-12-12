//! `LivingEntity.onClimbable` for mobs: the block a mob stands in, and the mods' say on whether it
//! is a ladder (`native_is_ladder`) and on whether the block under an open trapdoor makes the
//! trapdoor one (`native_makes_open_trapdoor_above_climbable`).
use crate::mobs::{Mob, MobWorld};
use horizon_core::jmath::Floor;
use horizon_core::position::BlockPos;

impl Mob {
    /// `LivingEntity.onClimbable` (`Spider.onClimbable`: the climbing flag):
    /// the block it stands in is `#minecraft:climbable` (vines, ladders,
    /// scaffolding...) or its mod parts' `is_ladder` says it is, or it is an open trapdoor over
    /// a ladder facing the same way, as the parts of the block below may decide
    /// (`trapdoorUsableAsLadder`). A mob gliding (`isFallFlying`) through a
    /// `#minecraft:can_glide_through` block (vines) is not on it: that test
    /// comes first.
    pub fn on_climbable(&self, w: &MobWorld) -> bool {
        if self.kind.flags.climber {
            return self.climbing;
        }
        // `AbstractHorse.onClimbable`, `Ghast.onClimbable`, `Phantom.onClimbable`
        // and `HappyGhast.onClimbable` are a plain false: no horse, donkey,
        // mule, undead horse, llama, trader llama, camel or camel husk (nor
        // those flying monsters) is ever on a climbable block, whatever it
        // stands in.
        if crate::mobs::equine::is_equine(self.species())
            || matches!(
                self.species(),
                crate::mobs::Species::Ghast
                    | crate::mobs::Species::Phantom
                    | crate::mobs::Species::HappyGhast
            )
        {
            return false;
        }
        let (x, y, z) = (
            self.position.x.floor_i32(),
            self.position.y.floor_i32(),
            self.position.z.floor_i32(),
        );
        let state = w.world.block(x, y, z);
        let info = w
            .climbing
            .get(state)
            .unwrap_or(horizon_world::climbing::ClimbingState::EMPTY);
        // Almost every block (including air) has no climbing, gliding, or open-trapdoor
        // behavior; when no mod hooks `is_ladder`, short-circuit without touching `BlockFacts`.
        if info.is_empty() && !w.asks_is_ladder {
            return false;
        }
        if self.extra.fall_flying && info.is_glide_through() {
            return false;
        }
        // `IBlockExtension.isLadder`: the block's parts answer after the tag.
        let mut ladder = info.is_climbable();
        if w.asks_is_ladder {
            crate::motion::native_is_ladder(
                w.loop_context,
                self.id,
                BlockPos::new(x, y, z),
                state,
                &mut ladder,
            );
        }
        if ladder {
            return true;
        }
        let Some(facing) = info.open_trapdoor_facing() else {
            return false;
        };
        // `IBlockExtension.makesOpenTrapdoorAboveClimbable`: the parts of the block below answer
        // after vanilla's ladder test.
        let below_state = w.world.block(x, y - 1, z);
        let mut climbable = w
            .climbing
            .get(below_state)
            .is_some_and(|below| below.ladder_facing() == Some(facing));
        crate::motion::ladder::native_makes_open_trapdoor_above_climbable(
            w.loop_context,
            below_state,
            BlockPos::new(x, y - 1, z),
            state,
            &mut climbable,
        );
        climbable
    }

    /// What `on_climbable` depends on: the block cell it stands in, that
    /// block, the block below (the open-trapdoor-over-a-ladder case) and its
    /// fall-flying flag (the glide-through case).
    fn climbable_key(&self, w: &MobWorld) -> ([i32; 3], u32, u32, bool) {
        let (x, y, z) = (
            self.position.x.floor() as i32,
            self.position.y.floor() as i32,
            self.position.z.floor() as i32,
        );
        (
            [x, y, z],
            w.world.block(x, y, z).0,
            w.world.block(x, y - 1, z).0,
            self.extra.fall_flying,
        )
    }

    /// `on_climbable` for a tick-start refresh: the cached value when the key
    /// it was worked out for still matches (the mod hooks are pure functions
    /// of their inputs, so the answer is the recomputed one), else the fresh
    /// value with its key to store (`None` stores nothing). Climbers answer
    /// from their climbing flag alone, which no key captures, so they always
    /// compute (and that computation reads no blocks).
    pub fn climbable_value(&self, w: &MobWorld) -> (bool, Option<([i32; 3], u32, u32, bool)>) {
        if self.kind.flags.climber {
            return (self.on_climbable(w), None);
        }
        let key = self.climbable_key(w);
        if self.climbable_key == key {
            (self.on_climbable, None)
        } else {
            (self.on_climbable(w), Some(key))
        }
    }

    /// Refresh the cached `on_climbable` this mob's own push step reads: the
    /// tick-start value stands while neither the mob nor the block it stands
    /// in (or below it) changed since.
    pub fn compute_on_climbable(&mut self, w: &MobWorld) -> bool {
        let (value, key) = self.climbable_value(w);
        self.on_climbable = value;
        if let Some(key) = key {
            self.climbable_key = key;
        }
        value
    }
}
