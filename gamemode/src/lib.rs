mod common;
mod handlers;
mod utils;

mod config;

use handlers::{command::CommandHandler, players::PlayerHandler};

#[omprs::main]
pub fn main() {
    // Setup logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();

    match config::ServerConfig::init() {
        Ok(_) => log::info!("Server Config: {}", config::ServerConfig::get()),
        Err(e) => log::error!("Server Config: {}", e),
    }

    omprs::register!(PlayerHandler, CommandHandler);
}
