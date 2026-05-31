//! Rust SDK for developing open.mp gamemodes
#[macro_use]
pub mod runtime;

pub mod api;
pub mod logger;

pub use api::*;
pub use logger::*;
pub use omprs_core::ComponentVersion;
pub use omprs_core::OMPRS_COMPONENT_CREATE as Component_Create;
pub use omprs_core::gen_uid;
pub use omprs_core::types;
pub use omprs_core::{
    init_functions, main, Events, Colour,
    register_app, BEVY_APP, queue_api_call, Runtime,
};
pub use omprs_core::bevy::*;

// Re-export Bevy crates for the gamemode developer
pub use bevy_app;
pub use bevy_ecs;
pub use bevy_log;
