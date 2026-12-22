# Bevy ECS Guide for `omprs` Developers

If you come from **Pawn**, **C++**, or traditional object-oriented gamemodes, Bevy ECS can feel unfamiliar at first. This guide explains the core ideas step by step using real `omprs` examples.

---

## 1. Mental Model: Pawn vs. Bevy ECS

Instead of putting data in giant global arrays (`new PlayerMoney[MAX_PLAYERS]`) and logic inside huge callbacks (`OnPlayerCommandText`), **ECS (Entity Component System)** splits your gamemode into three small pieces:

| Concept | Pawn Equivalent | What It Means in `omprs` |
| :--- | :--- | :--- |
| **Entity** | A slot ID (`playerid`, `vehicleid`) | A lightweight unique ID representing one object in the world (e.g., a connected player). |
| **Component** | `PlayerMoney[playerid]` | A plain Rust `struct` attached to an Entity (e.g., `Money(i32)`, `AdminLevel(u8)`). |
| **System** | Code inside a timer / `OnGameModeInit` | A normal Rust function that reads/writes Components and Resources every tick. |
| **Resource** | Global server variable (`gServerOpen`) | A single shared value stored once in `App` (e.g., `ServerConfig`, `OnlineCount`). |
| **Observer (`On<T>`)** | Callback (`OnPlayerConnect`) | A function that runs **immediately** when an open.mp event fires. |

---

## 2. Setting Up Your `App`

Think of `App` as the container that holds all your Entities, Components, Resources, Systems, and Observers.

```rust
use bevy_app::{App, Update};
use omprs::prelude::*;

#[derive(Resource, Default)]
struct ServerStats {
    total_joins: u64,
}

#[omprs::main(name = "My ECS Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);

    let mut app = App::new();

    // Optional: run Bevy Update systems every 50ms (~20 Hz) instead of every server tick
    app.insert_resource(BevyTickConfig::from_millis(50));

    // Register global state (Resources)
    app.init_resource::<ServerStats>();

    // Register event callbacks (Observers) — fire immediately on open.mp events
    app.add_observer(on_player_connect);
    app.add_observer(on_player_disconnect);
    app.add_observer(on_player_command);

    // Register repeating logic (Systems) — run inside OMPRS_OnTick
    app.add_systems(Update, log_online_players);

    register_app(app);
}
```

> **Tip:** Observers (`add_observer`) react immediately when open.mp triggers a callback. Systems (`add_systems(Update, ...)`) run periodically on the tick loop.

---

## 3. Storing Per-Player Data with Components

Define small `struct`s with `#[derive(Component)]` for each piece of data a player owns. Attach them to an Entity on connect, and `despawn()` the Entity on disconnect so memory is cleaned up automatically.

```rust
use bevy_ecs::prelude::*;
use omprs::prelude::*;

#[derive(Component)]
struct Money(i32);

#[derive(Component)]
struct AdminLevel(u8);

fn on_player_connect(
    trigger: On<PlayerConnectEvent>,
    mut commands: Commands,
    mut stats: ResMut<ServerStats>,
) {
    let player = trigger.player;
    stats.total_joins += 1;

    // Create a Bevy Entity for this player and attach components (including `Player`)
    commands.spawn((
        player,
        Money(1_000),
        AdminLevel(0),
    ));

    let _ = player.send_client_message(
        Colour::from_rgba(0x33AA_33FF),
        &format!("Welcome! Total joins since start: {}", stats.total_joins),
    );
}
```

### Cleaning Up on Disconnect

Find the Entity matching the disconnecting `Player` and despawn it:

```rust
fn on_player_disconnect(
    trigger: On<PlayerDisconnectEvent>,
    mut commands: Commands,
    query: Query<(Entity, &Player)>,
) {
    let leaving_id = trigger.player.get_id();
    for (entity, player) in &query {
        if player.get_id() == leaving_id {
            commands.entity(entity).despawn();
            break;
        }
    }
}
```

---

## 4. Reading & Updating Data with `Query`

A `Query` asks Bevy: *"Give me every Entity that has these Components."*

- `&T` = read-only borrow
- `&mut T` = mutable borrow (you can change the value)
- `With<T>` = filter without reading `T`'s fields

### Example: Giving Money in a Command

```rust
fn on_player_command(
    trigger: On<PlayerCommandTextEvent>,
    mut query: Query<(&Player, &mut Money)>,
) {
    if trigger.message == "/bonus" {
        let sender_id = trigger.player.get_id();

        for (player, mut money) in &mut query {
            if player.get_id() == sender_id {
                money.0 += 500;
                let _ = player.send_client_message(
                    Colour::from_rgba(0xFFFF_00FF),
                    &format!("You received $500! Balance: ${}", money.0),
                );
                break;
            }
        }

        // Tell open.mp we handled the command (`badret = true` stops "Unknown command")
        trigger.handled.set(true);
    }
}
```

---

## 5. Returning Values to open.mp (`EventReturn`)

Some open.mp callbacks check a `bool` return value. In `omprs`, cancellable events include a `handled: EventReturn<bool>` field.

Call `trigger.handled.set(value)` to control what open.mp does next:

| Event Category | Default | Setting `false` | Setting `true` |
| :--- | :--- | :--- | :--- |
| `PlayerCommandTextEvent` | `false` | Unknown command | Command handled (stops default) |
| `RconLoginAttemptEvent` | `false` | Continue default | Block/stop default |
| `ConsoleTextEvent` | `false` | Continue default | Handled (stops default) |
| `NpcGiveDamageEvent` | `false` | Allow/default per C-API | Stop default (`badret = true`) |
| Most gameplay events (`PlayerTextEvent`, `PlayerUpdateEvent`, `PlayerShot*Event`, `VehicleModEvent`, `NpcTakeDamageEvent`, etc.) | `true` | **Cancel** action (`badret = false`) | **Allow** action |

---

## 6. Writing Periodic Systems (`Update`)

Use `Update` systems for repeating logic—like paychecks, anti-cheat checks, or periodic status logs.

```rust
fn log_online_players(query: Query<&Player>) {
    let count = query.iter().count();
    log::debug!("Currently tracked player entities: {count}");
}
```

> **Important:** `Update` systems only run inside `OMPRS_OnTick`. With `BevyTickConfig::from_millis(50)`, this runs roughly 20 times per second instead of every single server tick.

---

## 7. Common Pitfalls for Beginners

1. **Forgetting `commands` are deferred**: `commands.spawn(...)` and `commands.entity(e).despawn()` are applied at the end of the schedule/flush, not mid-function.
2. **Blocking inside an Observer or System**: Never call `reqwest::blocking::get(...)` or heavy SQL queries directly inside `on_player_connect` or an `Update` system. Use `std::thread::spawn` + `queue_api_call` / `queue_world_call` (see [Async & Heavy I/O Guide](async-io.md)).
3. **Sending `Player` / `Vehicle` / `NPC` handles to another thread**: Those handles wrap raw C++ pointers and must **only** be touched on the main thread. Send primitive IDs (or `SessionToken`) across threads instead.
4. **Calling `register_app(app)` more than once**: Build one `App` in `main()` and register it once. Split large gamemodes into Bevy `Plugin`s (`app.add_plugins(MyFeaturePlugin)`).
5. **Forgetting `trigger.handled.set(true)` in `/commands`**: Without it, open.mp prints `SERVER: Unknown command.` even though your code ran.
