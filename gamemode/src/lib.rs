use omprs::{types::colour::Colour, *};

struct MyPlugin;

impl Events for MyPlugin {
    fn on_player_connect(&mut self, player: Player) {
        let _ = player.send_client_message(Colour::from_rgba(0xFFFFFFFF), "Hello World");
    }
}

#[omprs::main]
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp(None)
        .init();

    log::info!("Hello World");
    register!(MyPlugin);
}
