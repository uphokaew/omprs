# 07 · Macros & Logging

---

## `#[omprs::main]`

Procedural macro from `omprs-macros` that generates the required open.mp C-API component entrypoint (`Component_Create`, version metadata, and tick/event hooks) around your Rust `main()` function.

```rust
#[omprs::main(name = "My Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins(StarterPlugin);
    register_app(app);
}
```

### Supported Attributes
- `name = "..."` — component display name printed by open.mp on load (defaults to `"OMPRS Gamemode"`).
- `version = (major, minor, patch, build)` — 4-part `ComponentVersion` tuple.

---

## `native!`

Procedural macro for exposing custom Rust functions as callable natives (e.g., for interoperability with Pawn scripts or external open.mp components).

```rust
#[omprs::native(name = "MyCustomNative")]
fn my_custom_native(player: Player, amount: i32) -> i32 {
    // implementation
    amount
}
```

> Full macro expansion docs are available in `rustdoc` under `omprs_macros`.

---

## Thread-Safe Logging (`OmpLogger`)

`omprs::init_omp_logger(level)` installs `OmpLogger` as the global `log` backend, routing `log::error!`, `log::warn!`, `log::info!`, `log::debug!`, and `log::trace!` into the open.mp server console.

### Thread Safety Behavior
- Calls on the **open.mp main thread** forward directly to the server logger.
- Calls from **background worker threads** (e.g. inside `spawn_task` / `spawn_player_task`) are **automatically queued onto `API_QUEUE`** and flushed safely on the main thread.
- Records below the configured `log::Level` are dropped immediately with zero allocation.

```rust
let _ = omprs::init_omp_logger(log::Level::Info);

log::info!("Gamemode initialized");
log::warn!("Queue depth is high: {}", omprs::runtime::api_queue_len());
```
