//! Checkpoint and race checkpoint types and helpers.
//!
//! Defines standard cylindrical checkpoints, race checkpoint variants, and coordinates.

use crate::types::vector::Vector3;
pub mod events;
pub mod functions;
pub use functions::load_functions;

/// Visual style for race checkpoints shown on the radar and world.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum RaceCheckpointType {
    /// Normal ground checkpoint (points toward the next position).
    Normal = 0,
    /// Ground finish checkpoint (checkered flag, no next arrow).
    Finish,
    /// Empty checkpoint cylinder without inner indicator.
    Nothing,
    /// Normal aerial checkpoint ring for aircraft.
    AirNormal,
    /// Finish aerial checkpoint ring.
    AirFinish,
    /// Aerial ring that rotates and stops.
    AirOne,
    /// Aerial ring that pulses in size.
    AirTwo,
    /// Aerial ring that swings down and up.
    AirThree,
    /// Aerial ring that swings up and down.
    AirFour,
    /// No active race checkpoint.
    None,
}

/// Geometry and type data for a race checkpoint.
pub struct PlayerRaceCheckPointData {
    /// Primary checkpoint position.
    pub center_pos: Vector3,
    /// Next checkpoint position used to orient the directional arrow.
    pub next_pos: Vector3,
    /// Checkpoint radius.
    pub radius: f32,
}

impl PlayerRaceCheckPointData {
    #[must_use]
    pub fn new(center_pos: Vector3, next_pos: Vector3, radius: f32) -> Self {
        Self {
            center_pos,
            next_pos,
            radius,
        }
    }
}

/// Geometry data for a standard red cylindrical checkpoint.
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerCheckPointData {
    /// Center position on the ground (`center_pos`).
    pub center_pos: Vector3,
    /// Checkpoint radius.
    pub radius: f32,
}

impl PlayerCheckPointData {
    #[must_use]
    pub fn new(center_pos: Vector3, radius: f32) -> Self {
        Self { center_pos, radius }
    }
}
