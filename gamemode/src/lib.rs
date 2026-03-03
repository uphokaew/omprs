pub mod common;
pub mod core;
pub mod modules;

use omprs::register;

#[omprs::main]
pub fn main() {
    // Setup logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();

    log::info!("Starting feature-based gamemode...");

    // Initialize core systems (e.g. Database, Configs)
    core::init();

    // Instantiate your feature modules
    let player_core_module = modules::player_core::PlayerCoreModule::new();
    let auth_module = modules::auth::AuthModule::new();

    // Register all modules into the open.mp runtime simultaneously
    register!(
        player_core_module,
        auth_module //, vehicle_module, etc..
    );
}
