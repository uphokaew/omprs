# 05. Script Structure, Basics & Modular Design

This chapter covers how to structure a maintainable gamemode, when to choose each `omprs` primitive, and how multiple modules can react to the same open.mp callback cleanly without blocking each other.

---

## 1. Recommended Gamemode Layout

Organize features as independent Bevy `Plugin` modules:

```text
my_gamemode/
├── Cargo.toml
└── src/
    ├── lib.rs          # entry point, logger, config, plugin registration
    ├── state.rs        # shared Components & Resources (PlayerId, Money, SessionTracker)
    ├── auth/
    │   ├── mod.rs      # AuthPlugin
    │   └── events.rs   # On<PlayerConnectEvent>, On<PlayerDisconnectEvent>
    ├── economy/
    │   ├── mod.rs      # EconomyPlugin
    │   ├── events.rs   # On<PlayerConnectEvent> (initialize balance)
    │   └── commands.rs # /money, /pay
    ├── vehicles/
    │   └── mod.rs      # VehiclePlugin (spawn, On<VehicleDeathEvent>)
    └── commands/
        └── mod.rs      # general commands (/ping, /help, /stats)
```

---

## 2. Which Primitive Should I Use?

| Scenario | Recommended Tool | Why |
|---|---|---|
| React immediately to an open.mp event (connect, chat, command, vehicle death) | `app.add_observer(fn_name)` (`On<T>`) | Runs synchronously on the callback; can set `EventReturn` (`bool`) |
| Periodic logic (payday, AFK check, HUD refresh) | `app.add_systems(Update, fn_name)` + `BevyTickConfig` | Decoupled from callbacks with configurable cadence |
| Heavy / blocking I/O (HTTP, SQL, file I/O) | `std::thread::spawn` + `queue_api_call` | Keeps the main tick thread responsive for all players |
| Mutate Bevy `Resource`/`Entity` from a worker thread | `std::thread::spawn` + `queue_world_call` | Safe `&mut World` access on the main thread |
| Group a feature so teammates can work independently | `impl Plugin for XxxPlugin` | Clean separation; enable/disable in a single line |

---

## 3. Key Advantage: Multiple Non-Conflicting Observers

In Pawn, sharing `OnPlayerConnect` across `auth.pwn`, `economy.pwn`, and `welcome.pwn` requires centralizing code or relying on macro hooks (`y_hooks`). In `omprs`, **every module registers its own observer independently**:

```rust
// src/welcome.rs
pub fn on_connect_welcome(trigger: On<PlayerConnectEvent>) {
    let _ = trigger.player.send_client_message(
        Colour::from_rgba(0x33AA_33FF),
        "Welcome to the server!",
    );
}

// src/auth.rs
pub fn on_connect_session(trigger: On<PlayerConnectEvent>) {
    let token = crate::state::sessions().begin_session(trigger.player.get_id());
    log::info!("Session started: player={} gen={}", token.player_id, token.generation);
}

// src/economy.rs
pub fn on_connect_load_money(trigger: On<PlayerConnectEvent>) {
    let token = crate::state::sessions().begin_session(trigger.player.get_id());
    std::thread::spawn(move || {
        let money = 2_500; // simulated DB result
        queue_api_call(Box::new(move || {
            if !crate::state::sessions().is_valid(token) {
                return;
            }
            if let Some(p) = Player::from_id(token.player_id) {
                let _ = p.give_money(money);
            }
        }));
    });
}
```

> **Note**: In production code, call `begin_session` in a single place (e.g., `auth.rs`) and share that token with other modules so the session generation is incremented once per connection.

Wire them together in `src/lib.rs`:

```rust
app.add_observer(welcome::on_connect_welcome);
app.add_observer(auth::on_connect_session);
app.add_observer(economy::on_connect_load_money);
```

Benefits:
- **Clean separation of concerns** across files and teams.
- **Fast onboarding**: contributors add new plugins without editing existing gameplay files.
- **Non-blocking connections**: player A's DB/HTTP work runs on a worker thread while player B connects and plays immediately.

---

## 4. Core open.mp Patterns

### 4.1 Commands
```rust
fn on_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/heal" {
        let _ = trigger.player.set_health(100.0);
        let _ = trigger.player.send_client_message(Colour::from_rgba(0x00FF_00FF), "HP restored!");
        trigger.handled.set(true);
    }
}
```

### 4.2 Colours & Messages
```rust
let green = Colour::from_rgba(0x33AA_33FF);
let _ = player.send_client_message(green, "Operation completed.");
```

### 4.3 Disconnect Cleanup
```rust
fn on_disconnect(trigger: On<PlayerDisconnectEvent>) {
    let pid = trigger.player.get_id();
    crate::state::sessions().end_session(pid);
    log::info!("Player {pid} disconnected (reason = {:?})", trigger.reason);
}
```

### 4.4 Native API Coverage
`omprs` exposes **772 native functions** across open.mp domains:
- **Player**, **Vehicle**, **Object / PlayerObject**, **TextDraw / PlayerTextDraw** (including `set_proportional`)
- **Actor**, **GangZone**, **Pickup**, **Menu**, **Class**, **Model**, **Dialog**
- **NPC** (54 functions + 22 events)
- **Config & Recording**: `config_get_as_bool`, `config_get_as_int`, `config_get_as_float`, `config_get_as_string`, `recording_start`, `recording_stop`

Next: [06. Advanced Callbacks, Async I/O, Performance & Production Checklist](06-advanced-best-practices.md)
