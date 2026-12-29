//! Raw open.mp Checkpoint C-API native bindings generated via `native!`.
//!
//! Symbol addresses are resolved at startup by `load_function!` and invoked
//! through the safe wrapper methods in the parent `checkpoints` module.

use crate::players::Player;
use omprs_ecs_macros::native;

native!(Checkpoint_Set, player : struct Player, x : f32, y : f32, z : f32, radius : f32, -> bool);
native!(Checkpoint_Disable, player : struct Player, -> bool);
native!(Checkpoint_IsPlayerIn, player : struct Player, -> bool);
native!(Checkpoint_IsActive, player : struct Player, -> bool);
native!(Checkpoint_Get, player : struct Player, x : mut f32, y : mut f32, z : mut f32, radius: mut f32, -> bool);
native!(RaceCheckpoint_Set, player : struct Player, cp_type : i32, x : f32, y : f32, z : f32, next_x : f32, next_y : f32, next_z : f32, radius : f32, -> bool);
native!(RaceCheckpoint_Disable, player : struct Player, -> bool);
native!(RaceCheckpoint_IsPlayerIn, player : struct Player, -> bool);
native!(RaceCheckpoint_IsActive, player : struct Player, -> bool);
native!(RaceCheckpoint_Get, player : struct Player, x : mut f32, y : mut f32, z : mut f32, next_x : mut f32, next_y : mut f32, next_z : mut f32, radius : mut f32, -> bool);

#[doc(hidden)]
pub fn load_functions() {
    load_function!(Checkpoint_Set);
    load_function!(Checkpoint_Disable);
    load_function!(Checkpoint_IsPlayerIn);
    load_function!(Checkpoint_IsActive);
    load_function!(Checkpoint_Get);
    load_function!(RaceCheckpoint_Set);
    load_function!(RaceCheckpoint_Disable);
    load_function!(RaceCheckpoint_IsPlayerIn);
    load_function!(RaceCheckpoint_IsActive);
    load_function!(RaceCheckpoint_Get);
}
