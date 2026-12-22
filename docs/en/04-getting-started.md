# 04. Getting Started, Building & Deploying

Walk through installing prerequisites, creating your first `cdylib` gamemode, compiling `.so` / `.dll`, deploying it to an open.mp server, and verifying it works.

---

## 1. Prerequisites

- **Rust toolchain**: stable **1.85+** (edition `2024`)
- **32-bit target** (open.mp servers are 32-bit):
  - **Linux**:
    ```bash
    rustup target add i686-unknown-linux-gnu
    sudo apt-get update && sudo apt-get install -y gcc-multilib g++-multilib
    ```
  - **Windows**:
    ```powershell
    rustup target add i686-pc-windows-msvc
    ```
    *(Requires Visual Studio Build Tools with the C++ desktop workload.)*
- **open.mp server** with the **C-API component** (`CAPI.so` on Linux / `CAPI.dll` on Windows) enabled inside `components/`.

---

## 2. Create a `cdylib` Gamemode Crate

```bash
cargo new --lib my_gamemode
cd my_gamemode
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
omprs-core = { path = "../omprs/omprs-core" } # needed for runtime::PlayerSessionTracker / API queue
bevy_app = { version = "0.18.1", default-features = false }
bevy_ecs = { version = "0.18.1", default-features = false }
log = "0.4"

# Add an empty [workspace] table if this crate lives inside the omprs repo directory:
# [workspace]
```

---

## 3. Write the Entry Point (`src/lib.rs`)

```rust
use bevy_app::App;
use omprs::prelude::*;
use omprs_core::runtime::set_api_queue_budget;

#[omprs::main(name = "My Gamemode", version = (0, 1, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);
    set_api_queue_budget(128);

    let max_players = config_get_as_int("max_players");
    log::info!("My Gamemode starting (max_players = {max_players})");

    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(0));
    app.add_observer(on_player_connect);
    app.add_observer(on_player_command);

    register_app(app);
}

fn on_player_connect(trigger: On<PlayerConnectEvent>) {
    let _ = trigger.player.send_client_message(
        Colour::from_rgba(0x33AA_33FF),
        "Welcome to open.mp with omprs!",
    );
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/ping" {
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0xFFFF_FFFF),
            "Pong!",
        );
        trigger.handled.set(true);
    }
}
```

---

## 4. Build `.so` / `.dll`

### Linux (32-bit)
```bash
cargo build --release --target i686-unknown-linux-gnu
# Output: target/i686-unknown-linux-gnu/release/libmy_gamemode.so

# Building the bundled example:
cargo build --release \
  --manifest-path examples/hello_gamemode/Cargo.toml \
  --target i686-unknown-linux-gnu
# Output: examples/hello_gamemode/target/i686-unknown-linux-gnu/release/libhello_gamemode.so
```

### Windows (32-bit)
```powershell
cargo build --release --target i686-pc-windows-msvc
# Output: target\i686-pc-windows-msvc\release\my_gamemode.dll
```

*(Omit `--release` during development for much faster incremental builds; artifacts appear under `debug/` instead of `release/`.)*

---

## 5. Deploy to Your open.mp Server

```text
omp-server/
├── omp-server              # (omp-server.exe on Windows)
├── config.json
└── components/
    ├── CAPI.so             # (CAPI.dll on Windows — required!)
    └── libmy_gamemode.so   # (my_gamemode.dll on Windows)
```

1. Ensure the **C-API component** (`CAPI.so` / `CAPI.dll`) is installed and enabled in `components/`.
2. Copy your compiled `.so` / `.dll` into `components/`.
3. Start the open.mp server.

---

## 6. Verify It Works

1. Check the server console log for:
   ```text
   My Gamemode starting (max_players = ...)
   ```
2. Join the server → you should receive `"Welcome to open.mp with omprs!"`.
3. Type `/ping` → you should receive `"Pong!"`.

---

## 7. Tests & Linting

```bash
cargo test -p omprs-core --target i686-unknown-linux-gnu
cargo clippy --workspace --target i686-unknown-linux-gnu --all-targets
```

Next: [05. Script Structure, Basics & Modular Design](05-scripting-basics.md)
