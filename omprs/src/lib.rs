//! Rust SDK for developing open.mp gamemodes
#[macro_use]
pub mod runtime;

pub use ::tokio;

pub mod api;
pub mod logger;

pub use api::*;
pub use logger::*;
pub use omprs_core::ComponentVersion;
pub use omprs_core::OMPRS_COMPONENT_CREATE as Component_Create;
pub use omprs_core::gen_uid;
pub use omprs_core::types;
pub use omprs_core::{init_functions, main};

// feature-gated or universally available runner
pub mod server;
