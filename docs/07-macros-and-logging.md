# 07 · Macros & Logging

---

## `#[omprs_ecs::main]`

Procedural macro from `omprs-ecs-macros` that generates the required open.mp C-API component entrypoint (`Component_Create`, version metadata, and tick/event hooks) around your Rust `main()` function.

```rust
#[omprs_ecs::main(name = "My Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins(StarterPlugin);
    register_app(app);
}
```

### Supported Attributes
- `name = "..."` — component display name printed by open.mp on load (defaults to `"OMPRS-ECS Gamemode"`).
- `version = (major, minor, patch, build)` — 4-part `ComponentVersion` tuple.

---

## `native!`

Function-like procedural macro (`#[proc_macro]`) from `omprs-ecs-macros` used inside `omprs-ecs-core` to bind **outbound open.mp C-API functions**.

Return type rules:
- Omitted (`()`) — void C-API call; no-op when the symbol address is `0`.
- `-> <Type>` — value return; returns `Default::default()` when unloaded.
- `-> struct <Type>` — opaque handle return wrapped in `Option<Type>`; returns `None` when unloaded or null.

```rust
native!(Player_GetName, player: struct Player, name: mut str, name_len: usize, -> i32);
native!(Core_Stop);
native!(Player_FromID, id: i32, -> struct Player);
```

*(Inbound server callbacks/events are registered separately via `add_handler!` in `omprs-ecs-core`.)*

> Full macro expansion docs are available in `rustdoc` under `omprs_ecs_macros`.

---

## Thread-Safe Logging (`OmpLogger`)

`omprs_ecs::init_omp_logger(level)` installs `OmpLogger` as the global `log` backend, routing `log::error!`, `log::warn!`, `log::info!`, `log::debug!`, and `log::trace!` into the open.mp server console.

### Thread Safety Behavior
- Calls on the **open.mp main thread** forward directly to the server logger.
- Calls from **background worker threads** (e.g. inside `spawn_task` / `spawn_player_task`) are **automatically queued onto `API_QUEUE`** and flushed safely on the main thread.
- Records below the configured `log::Level` are dropped immediately with zero allocation.

```rust
let _ = omprs_ecs::init_omp_logger(log::Level::Info);

log::info!("Gamemode initialized");
log::warn!("Queue depth is high: {}", omprs_ecs::runtime::api_queue_len());
```
