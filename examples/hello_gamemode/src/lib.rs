use bevy_app::App;
use omprs::prelude::*;
use omprs_core::runtime::{PlayerSessionTracker, queue_api_call, set_api_queue_budget};
use std::sync::OnceLock;

fn sessions() -> &'static PlayerSessionTracker {
    static TRACKER: OnceLock<PlayerSessionTracker> = OnceLock::new();
    TRACKER.get_or_init(PlayerSessionTracker::new)
}

#[omprs::main(name = "Hello Gamemode", version = (0, 1, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);
    set_api_queue_budget(128);

    let max_players = config_get_as_int("max_players");
    log::info!("Hello Gamemode starting (config max_players = {max_players})");

    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(0));
    app.add_observer(on_player_connect);
    app.add_observer(on_player_disconnect);
    app.add_observer(on_player_command);
    app.add_observer(on_npc_create);
    register_app(app);
}

fn on_player_connect(trigger: On<PlayerConnectEvent>) {
    let player = trigger.player;
    let token = sessions().begin_session(player.get_id());
    let _ = player.send_client_message(Colour::from_rgba(0x33AA_33FF), "Welcome to omprs!");

    // Offload blocking work (e.g. HTTP/DB) off the main tick thread:
    std::thread::spawn(move || {
        let greeting = format!("Async task finished for player {}", token.player_id);
        queue_api_call(Box::new(move || {
            if !sessions().is_valid(token) {
                return;
            }
            log::info!("{greeting}");
        }));
    });
}

fn on_player_disconnect(trigger: On<PlayerDisconnectEvent>) {
    sessions().end_session(trigger.player.get_id());
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/ping" {
        let _ = trigger.player.send_client_message(Colour::from_rgba(0xFFFF_FFFF), "Pong!");
        trigger.handled.set(true);
    }
}

fn on_npc_create(trigger: On<NpcCreateEvent>) {
    log::info!("NPC created: id={}", trigger.npc.get_id());
}
