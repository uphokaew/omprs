# 01 · Getting Started

This guide walks you through installing the 32-bit Rust toolchain, creating your first pure-ECS gamemode, compiling it as a native open.mp component (`.so` / `.dll`), and loading it into the server.

---

## Prerequisites

open.mp server components are **32-bit shared libraries (`cdylib`)**. Make sure the matching 32-bit Rust target is installed:

### Linux (`i686-unknown-linux-gnu`)

```bash
rustup toolchain install stable
rustup target add i686-unknown-linux-gnu
```

You also need a 32-bit C linker / multilib toolchain (for example on Debian/Ubuntu: `gcc-multilib` or `libc6-dev-i386`; on Arch: `lib32-gcc-libs`).

### Windows (`i686-pc-windows-msvc`)

```powershell
rustup toolchain install stable
rustup target add i686-pc-windows-msvc
```

Install Visual Studio Build Tools with the **Desktop development with C++** workload (x86/x64 build tools).

### Additional Requirement

- **Rust 1.85+** (workspace uses `edition = "2024"` and `resolver = "3"`).
- An **open.mp** server installation with the `capi` component available in `components/`.

---

## Create a New Gamemode Project

The fastest and cleanest way to start is copying `examples/ecs_blank_starter`.

### Option A — Install from `crates.io` (Recommended)

```bash
cargo new --lib my_gamemode
cd my_gamemode
cargo add omprs-ecs bevy_app@0.20.1 --no-default-features bevy_ecs@0.20.1 --no-default-features log
```

### Option B — Copy `Cargo.toml` Directly

```toml
[package]
name = "my_gamemode"
version = "0.1.0"
edition = "2024"

[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
omprs-ecs = "3.0.1" # or { path = "../omprs-ecs" } for local development
bevy_app = { version = "0.20.1", default-features = false }
bevy_ecs = { version = "0.20.1", default-features = false }
log = "0.4"
```

> **Why `default-features = false` on `bevy_app` / `bevy_ecs`?**
> open.mp gamemodes run inside a headless server loop. Disabling default Bevy features avoids pulling in unnecessary multi-threaded task pools, windowing, or rendering code and keeps binary size and compile times small.

### `src/lib.rs`

```rust
use omprs_ecs::prelude::*;
use std::collections::HashMap;

#[derive(Component, Clone, Copy)]
struct PlayerHandle(Player);

#[derive(Resource, Default)]
struct PlayerIndex {
    by_id: HashMap<i32, Entity>,
}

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

fn game_tick(_query: Query<&PlayerHandle>) {
    // Periodic ECS logic runs every BevyTickConfig interval (50 ms here).
}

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

#[omprs_ecs::main(name = "My Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins(StarterPlugin);
    register_app(app);

    log::info!("My Gamemode loaded. Try /ping in-game.");
}
```

---

## Build & Deploy

### Linux

```bash
cargo build --release --target i686-unknown-linux-gnu
cp target/i686-unknown-linux-gnu/release/libmy_gamemode.so /path/to/openmp/components/my_gamemode.so
```

### Windows

```powershell
cargo build --release --target i686-pc-windows-msvc
Copy-Item target\i686-pc-windows-msvc
elease\my_gamemode.dll C:\path	o\openmp\components\my_gamemode.dll
```

When you start the open.mp server, it discovers and loads the component from `components/` and prints:

```text
[Info] My Gamemode loaded. Try /ping in-game.
```

---

## Next Steps

- Understand how `omprs-ecs` bridges open.mp and Bevy ECS in [02 · Architecture](02-architecture.md).
- Learn idiomatic ECS patterns (dirty flags, plugins, observers) in [03 · Bevy ECS Guide](03-ecs-guide.md).
- Add background DB/HTTP work safely with [04 · Runtime & Async API](04-runtime-and-async.md).
