# 03. Bevy ECS 0.18.1 Guide for `omprs`

Coming from Pawn/SA-MP? This chapter maps every Bevy ECS concept (`App`, `Component`, `Resource`, `Observer`, `Commands`, `Query`, `Plugin`) directly to open.mp mental models.

---

## 1. Pawn → Bevy ECS Mental Model

| Pawn / open.mp Concept | Bevy ECS (`omprs`) | Example |
|---|---|---|
| Global variable (`new gServerTax;`) | **`Resource`** | `#[derive(Resource)] struct ServerSettings { tax_rate: f32 }` |
| Per-player array (`new pMoney[MAX_PLAYERS];`) | **`Component`** attached to an **`Entity`** | `#[derive(Component)] struct Money(i32);` |
| Internal ID for a player / vehicle record | **`Entity`** | Lightweight ID owning a set of components |
| `public OnPlayerConnect(playerid)` | **`Observer`** (`On<PlayerConnectEvent>`) | `app.add_observer(on_player_connect);` |
| `SetTimer("UpdateHUD", 1000, true)` | **`System`** in `Update` | `app.add_systems(Update, update_hud);` |
| Separate includes / `y_hooks` | **`Plugin`** | `app.add_plugins((AuthPlugin, EconomyPlugin));` |

---

## 2. The 6 Building Blocks

### 2.1 `App`
The central container for resources, observers, systems, and plugins. Register it once at startup via `register_app(app)`:

```rust
use bevy_app::App;
use omprs::prelude::*;

let mut app = App::new();
app.insert_resource(BevyTickConfig::from_millis(0));
app.add_observer(on_player_connect);
register_app(app);
```

### 2.2 `Component`
Data attached to an entity:

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct PlayerId(i32);

#[derive(Component)]
struct Money(i32);

#[derive(Component)]
struct LoggedIn; // marker component
```

### 2.3 `Resource`
Singleton state shared across the server:

```rust
#[derive(Resource, Default)]
struct ServerStats {
    total_joins: u64,
}
```
Register with `app.init_resource::<ServerStats>()` or `app.insert_resource(...)`.

### 2.4 `Observer` (`On<Event>`)
All 91 open.mp events (`PlayerConnectEvent`, `PlayerCommandTextEvent`, `NpcCreateEvent`, `TickEvent`, etc.) are dispatched as Bevy events:

```rust
fn on_player_connect(trigger: On<PlayerConnectEvent>, mut stats: ResMut<ServerStats>) {
    stats.total_joins += 1;
    let player = trigger.player;
    log::info!("Player {} joined (total joins = {})", player.get_id(), stats.total_joins);
}
```

### 2.5 `Commands` & `Query`
- `Commands` spawns, despawns, and inserts/removes components.
- `Query` iterates over all entities matching a component tuple.

```rust
fn on_player_connect_spawn(trigger: On<PlayerConnectEvent>, mut commands: Commands) {
    commands.spawn((
        trigger.player, // open.mp handles implement Component!
        PlayerId(trigger.player.get_id()),
        Money(1_000),
    ));
}

fn payday_system(mut query: Query<(&PlayerId, &mut Money), With<LoggedIn>>) {
    for (pid, mut money) in &mut query {
        money.0 += 500;
        log::debug!("Payday +500 for player {} (now {})", pid.0, money.0);
    }
}
```

### 2.6 `Plugin`
Bundle cohesive features so teams can work in parallel without touching `lib.rs`:

```rust
use bevy_app::{App, Plugin};

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EconomyConfig>()
            .add_observer(on_connect_init_money)
            .add_observer(on_money_command);
    }
}
```

```rust
app.add_plugins((AuthPlugin, EconomyPlugin, AdminPlugin));
```

---

## 3. `EventReturn` — Returning Values to open.mp

Callbacks that return `bool` use `EventReturn<bool>` (backed by `Arc<Mutex<T>>`), so multiple observers share the same return slot:

```rust
fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/ping" {
        let _ = trigger.player.send_client_message(Colour::from_rgba(0xFFFF_FFFF), "Pong!");
        trigger.handled.set(true); // Stop default "unknown command" handling
    }
}
```

---

## 4. Key Caveats in `omprs`

1. **Keep `default-features = false`** on `bevy_app` and `bevy_ecs` to stay single-threaded.
2. **Never send open.mp handles across threads**—pass `player_id` or `SessionToken` into worker threads and resolve the handle on the main thread inside `queue_api_call`.
3. **Despawn player entities on disconnect** to avoid stale state on reused IDs.
4. **Throttle `Update` with `BevyTickConfig`**: use `BevyTickConfig::from_millis(50)` or `100` for periodic systems (event observers always fire immediately).

Next: [04. Getting Started, Building & Deploying](04-getting-started.md)
