pub mod events;

#[omprs::main]
pub fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();

    log::info!("Omnivault Testbed starting...");

    omprs::register!(events::ServerEvents);
}
