# Getting Started with `omprs`

`omprs` is a 32-bit Rust SDK for writing [open.mp](https://open.mp/) gamemodes using the open.mp C-API and a single-threaded Bevy ECS runtime.

---

## 1. Prerequisites

- Rust toolchain (MSRV **1.85+**, edition 2024)
- The 32-bit Linux target (open.mp components are 32-bit):
  ```bash
  rustup target add i686-unknown-linux-gnu
  ```
- 32-bit C/C++ linker libraries (`gcc-multilib` / `g++-multilib` on Debian/Ubuntu)
- An open.mp server with the C-API component enabled

---

## 2. Create a Gamemode Crate

Create a `cdylib` crate and depend on `omprs`:

```bash
cargo new --lib my_gamemode
```

Update `Cargo.toml`:

```toml
[package]
name = "my_gamemode"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
omprs = { path = "../omprs/omprs" }
bevy_app = { version = "0.18.1", default-features = false }
bevy_ecs = { version = "0.18.1", default-features = false }
log = "0.4"
```

---

## 3. Add the Component Entry Point

Use `#[create_main]` to export `ComponentEntryPoint`, initialize the C-API symbols, install `OmpLogger`, and register your Bevy `App`:

```rust
use bevy_app::App;
use omprs::prelude::*;

#[create_main(name = "My Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(0)); // 0 = run every open.mp tick
    app.add_systems(bevy_app::Update, (on_connect, on_command));

    register_app(app);
    log::info!("My Gamemode loaded.");
}
```

---

## 4. Handle open.mp Events with Bevy ECS

All open.mp callbacks are dispatched on the main thread during `OMPRS_OnTick`. Read them as Bevy messages/events inside your systems:

```rust
fn on_connect(mut events: MessageReader<PlayerConnectEvent>) {
    for ev in events.read() {
        let player = ev.player;
        player.send_client_message(0x33AA33FF, "Welcome to the server!");
    }
}

fn on_command(mut events: MessageReader<PlayerCommandTextEvent>) {
    for ev in events.read() {
        if ev.text == "/ping" {
            ev.player.send_client_message(0xFFFFFFFF, "Pong!");
            ev.set_return(true); // Stop default unknown-command message
        }
    }
}
```

### Event Return Conventions (`badret`)

- For most gameplay callbacks (`onPlayerText`, `onPlayerUpdate`, `onPlayerShot*`, `onVehicleMod`, etc.), returning `true` **allows** the action and `false` **cancels** it.
- For `onPlayerCommandText` and `onRconLoginAttempt`, `true` means **handled / stop default** (`badret = true` in the open.mp C-API), while `false` lets the server continue default processing.

---

## 5. Run Heavy I/O (HTTP / Database) Off the Tick Thread

Never block inside an event handler or Bevy system—doing so freezes every player on the server. Spawn a worker thread and send game-state updates back through `queue_api_call` or `queue_world_call`.

Use `PlayerSessionTracker` to prevent **`player_id` reuse bugs** if a player disconnects and another player takes the same ID before the I/O call finishes:

```rust
use omprs::runtime::{PlayerSessionTracker, queue_api_call, queue_world_call};
use std::sync::{Arc, OnceLock};

fn sessions() -> &'static PlayerSessionTracker {
    static TRACKER: OnceLock<PlayerSessionTracker> = OnceLock::new();
    TRACKER.get_or_init(PlayerSessionTracker::new)
}

// 1. On player connect:
let token = sessions().begin_session(player.get_id());

// 2. Offload blocking work to a worker thread:
std::thread::spawn(move || {
    let profile_name = fetch_profile_from_db(token.player_id); // blocking I/O

    // 3. Marshal result safely back to the main thread for the next tick:
    queue_api_call(Box::new(move || {
        if !sessions().is_valid(token) {
            return; // Player disconnected or ID was reused
        }
        log::info!("Loaded profile '{profile_name}' for player {}", token.player_id);
    }));
});

// Or mutate Bevy Resources/Messages directly on the main thread:
queue_world_call(Box::new(|world| {
    let _ = world; // insert resource or send message here
}));

// 4. On player disconnect:
sessions().end_session(player.get_id());
```

---

## 6. Tune `API_QUEUE` Budget & Backpressure

By default, `OMPRS_OnTick` drains up to `64` queued callbacks per tick to prevent lag spikes, and logs a warning when `1024` or more callbacks back up.

You can tune both at startup:

```rust
use omprs::runtime::{set_api_queue_budget, set_api_queue_warn_threshold};

set_api_queue_budget(128);
set_api_queue_warn_threshold(2048);
```

And you can throttle how often Bevy's `app.update()` runs using `BevyTickConfig`:

```rust
app.insert_resource(BevyTickConfig::from_millis(50)); // ~20 Hz
```

---

## 7. Build and Deploy (32-bit Linux)

```bash
cargo build --release --target i686-unknown-linux-gnu
```

Copy the compiled shared library (`target/i686-unknown-linux-gnu/release/libmy_gamemode.so`) into your open.mp server's `components/` directory and start the server.

---

## 8. Run Unit Tests

```bash
cargo test -p omprs-core --target i686-unknown-linux-gnu
```
