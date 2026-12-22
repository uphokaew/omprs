# 06. Advanced Callbacks, Async I/O, Performance & Production Checklist

Deep-dive guidance for building fast, safe, production-grade open.mp gamemodes with `omprs`.

---

## 1. Understanding `badret` & Callback Return Semantics

`omprs` sets default return values to match open.mp's `badret` specification:

| Event Group | Examples | `true` Means | `false` Means | `omprs` Default |
|---|---|---|---|---|
| **Handled / Intercept** (`badret = true`) | `PlayerCommandTextEvent`, `RconLoginAttemptEvent`, `ConsoleTextEvent`, `NpcGiveDamageEvent` | Handled / stop default behavior | Continue default processing | `false` |
| **Allow / Cancel** (`badret = false`) | `PlayerTextEvent`, `PlayerUpdateEvent`, `PlayerShot*`, `VehicleModEvent`, `NpcShot*` | **Allow** the action | **Cancel** the action | `true` |

```rust
fn on_command_guard(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/secret" && !is_admin(trigger.player.get_id()) {
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0xFF44_44FF),
            "You do not have permission.",
        );
        trigger.handled.set(true);
    }
}
```

---

## 2. Thread-Safe Async & Heavy I/O

Golden rule: **never block the main tick thread** (HTTP requests, SQL queries, password hashing, large file I/O).

### 2.1 Guarding Against `player_id` Reuse with `PlayerSessionTracker`

```rust
use omprs_core::runtime::{PlayerSessionTracker, queue_api_call, queue_world_call};
use std::sync::OnceLock;

pub fn sessions() -> &'static PlayerSessionTracker {
    static TRACKER: OnceLock<PlayerSessionTracker> = OnceLock::new();
    TRACKER.get_or_init(PlayerSessionTracker::new)
}

// 1) On connect: issue a generation-stamped token
let token = sessions().begin_session(player.get_id());

// 2) Offload blocking work
std::thread::spawn(move || {
    let loaded_name = format!("User_{}", token.player_id); // replace with DB/HTTP call

    // 3) Marshal back to the main thread
    queue_api_call(Box::new(move || {
        if !sessions().is_valid(token) {
            return; // Player disconnected or ID was reused
        }
        log::info!("Applied profile '{loaded_name}' to player {}", token.player_id);
    }));
});

// 4) Or mutate Bevy World directly on the main thread
queue_world_call(Box::new(|world| {
    let _ = world;
}));

// 5) On disconnect: invalidate token
sessions().end_session(player.get_id());
```

### 2.2 Tuning `API_QUEUE` & `BevyTickConfig`
- `set_api_queue_budget(n)` — max queued callbacks drained per tick (default `64`, clamped to `>= 1`)
- `set_api_queue_warn_threshold(n)` — emits `log::warn!` when backlog reaches `n` (default `1024`)
- `api_queue_len()` — current backlog size for metrics or `/stats`
- `BevyTickConfig::from_millis(ms)` — throttle `app.update()` (`0` = every tick, `50` = ~20 Hz)

---

## 3. Hot-Path Performance Tips

1. **Keep high-frequency callbacks lean** (`TickEvent`, `PlayerUpdateEvent`): avoid `format!`, heap allocations, and `info!` logging every tick; return early.
2. **Throttle non-realtime systems**: use `BevyTickConfig::from_millis(50)` or `100` for periodic `Update` systems.
3. **Cache local values**: fetch `player.get_id()` or position once per callback instead of repeatedly crossing FFI.
4. **Always ship `--release` builds**: the workspace enables `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`.

---

## 4. NPC, Config, Recording & Dynamic Handlers

- **Config API**:
  ```rust
  let max_players = config_get_as_int("max_players");
  let use_lan = config_get_as_bool("network.use_lan_mode");
  let gravity = config_get_as_float("game.gravity");
  let server_name = config_get_as_string("name");
  ```
- **NPC (22 events / 54 functions)**: observe `On<NpcCreateEvent>`, `On<NpcDeathEvent>`, `On<NpcFinishMoveEvent>`, `On<NpcShotPlayerEvent>`, etc.
- **Recording API**: `recording_start` / `recording_stop` for capturing NPC playback files.
- **Dynamic Unregistration**: `Event_RemoveHandler` / `Event_RemoveAllHandlers` in `omprs-core::events`.

---

## 5. Logging & Testing

- Initialize `omprs::init_omp_logger(log::Level::Info)` and use `log::trace!/debug!/info!/warn!/error!` instead of `println!`.
- Keep pure logic decoupled from C-API calls so `cargo test` runs fast without launching a server.
- Run before every release:
  ```bash
  cargo test -p omprs-core --target i686-unknown-linux-gnu
  cargo clippy --workspace --target i686-unknown-linux-gnu --all-targets
  ```

---

## 6. Production Release Checklist

- [ ] Built with `--release` for 32-bit (`i686-unknown-linux-gnu` or `i686-pc-windows-msvc`)
- [ ] No `.unwrap()`, `panic!()`, or blocking I/O on the main tick thread
- [ ] Every async callback touching a player validates `sessions().is_valid(token)` and calls `end_session` on disconnect
- [ ] `API_QUEUE_BUDGET` and `BevyTickConfig` tuned for target player count
- [ ] Both `CAPI.so`/`CAPI.dll` and your gamemode library are present in `components/`
- [ ] `cargo test` and `cargo clippy` pass with 0 errors and 0 warnings
- [ ] Verified at runtime on a real Windows server when deploying on Windows (`EnumProcessModules` fallback in `helper.rs`)

Back to index: [docs/README.md](../README.md)
