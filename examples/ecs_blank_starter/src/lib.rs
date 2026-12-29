//! Minimal empty starter gamemode showing the recommended `omprs-ecs` ECS layout.
//!
//! Start here when creating a new gamemode from scratch:
//! 1. **Component**: attach per-player / per-object state to a Bevy `Entity`.
//! 2. **Resource**: store shared state (such as `PlayerIndex` for O(1) ID -> `Entity` lookup).
//! 3. **Observer**: react to open.mp callbacks (`PlayerConnectEvent`, `PlayerCommandTextEvent`, ...).
//! 4. **System**: run periodic logic in `Update` (configured by `BevyTickConfig`).
//! 5. **Plugin**: group each feature (auth, inventory, jobs, ...) into its own `Plugin`.

use omprs_ecs::prelude::*;
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// 1. Components — data attached to each entity
// ---------------------------------------------------------------------------

/// Wraps the open.mp `Player` handle so systems can call player APIs.
#[derive(Component, Clone, Copy)]
struct PlayerHandle(#[allow(dead_code)] Player);

// Add your own per-player components here, e.g.:
// #[derive(Component, Default)]
// struct PlayerProfile { money: i32, level: u32 }

// ---------------------------------------------------------------------------
// 2. Resources — global shared state
// ---------------------------------------------------------------------------

/// O(1) lookup from open.mp numeric player ID to its Bevy `Entity`.
#[derive(Resource, Default)]
struct PlayerIndex {
    by_id: HashMap<i32, Entity>,
}

// ---------------------------------------------------------------------------
// 3. Plugin — register resources, systems, and observers for this feature
// ---------------------------------------------------------------------------

struct StarterPlugin;

impl Plugin for StarterPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BevyTickConfig::from_millis(50))
            .init_resource::<PlayerIndex>()
            .add_systems(Update, game_tick)
            .add_observer(on_player_connect)
            .add_observer(on_player_disconnect)
            .add_observer(on_player_command);
    }
}

// ---------------------------------------------------------------------------
// 4. Systems — periodic ECS logic (runs every `BevyTickConfig` interval)
// ---------------------------------------------------------------------------

fn game_tick(_query: Query<&PlayerHandle>) {
    // Put periodic ECS logic here.
    // Query only the components you need — no global locks or manual loops over IDs.
}

// ---------------------------------------------------------------------------
// 5. Observers — event-driven open.mp callbacks
// ---------------------------------------------------------------------------

fn on_player_connect(
    trigger: On<PlayerConnectEvent>,
    mut commands: Commands,
    mut index: ResMut<PlayerIndex>,
) {
    let player = trigger.player;
    let entity = commands.spawn(PlayerHandle(player)).id();
    index.by_id.insert(player.get_id(), entity);

    let _ = player.send_client_message(
        Colour::from_rgba(0x88FF88FF),
        "Welcome! Try /ping to verify your ECS gamemode.",
    );
}

fn on_player_disconnect(
    trigger: On<PlayerDisconnectEvent>,
    mut commands: Commands,
    mut index: ResMut<PlayerIndex>,
) {
    if let Some(entity) = index.by_id.remove(&trigger.player.get_id()) {
        commands.entity(entity).despawn();
    }
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message.trim() == "/ping" {
        trigger.handled.set(true);
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0x88CCFFFF),
            "Pong! ECS observer is running.",
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Entrypoint — initialize logger, build `App`, register with `omprs-ecs`
// ---------------------------------------------------------------------------

#[omprs_ecs::main(name = "ECS Blank Starter", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins(StarterPlugin);
    // Add more feature plugins as your gamemode grows:
    // app.add_plugins((AuthPlugin, EconomyPlugin, VehiclePlugin));
    register_app(app);

    log::info!("ECS Blank Starter loaded. Try /ping in-game.");
}
