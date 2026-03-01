pub mod events;
pub mod features;
pub mod helper;

use crate::events::Gamemode;
use omprs::register;

#[omprs::main]
pub fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();

    let game = Gamemode::new();
    register!(game);

    crate::features::server_time::init();
    crate::features::zone_display::init();
}
