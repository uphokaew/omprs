# 02. Practical Rust Primer for `omprs`

This chapter covers the exact subset of Rust you use daily when writing an open.mp gamemode with `omprs`, so you can read examples and start building right away.

---

## 1. Variables, Mutability (`mut`) & Common Types

Variables in Rust are **immutable by default**; add `mut` when you need to mutate them:

```rust
let max_players: i32 = 100;       // immutable
let mut online_count: i32 = 0;    // mutable
online_count += 1;
```

Types you will see often:
- Integers: `i32`, `u32`, `u8`, `usize`
- Floating point (coordinates, health, armor): `f32`
- Boolean: `bool`
- Strings: `&str` (borrowed read-only view) and `String` (owned, growable)

---

## 2. Ownership & Borrowing

- Every value has a single **owner**.
- Borrow read-only with `&T` (multiple readers allowed at once).
- Borrow mutably with `&mut T` (only one mutable borrower at a time).
- Memory is freed automatically when the owner goes out of scope—no GC and no manual `free`.

```rust
fn greet(name: &str) {
    log::info!("Hello, {name}!");
}

let player_name = String::from("Alice");
greet(&player_name); // borrowed, ownership stays here
greet(&player_name); // reusable
```

**Tip for `omprs`**: Handles like `Player`, `Vehicle`, `NPC`, and `Object` wrap open.mp C-API pointers. Use them on the main thread inside callbacks/observers, and never send them to worker threads—pass `player_id` or a `SessionToken` instead.

---

## 3. `Option<T>` & `Result<T, E>`

Rust has no silent `null` crashes, and you should **avoid `.unwrap()`** in production server code:

```rust
if let Some(player) = Player::from_id(player_id) {
    let _ = player.send_client_message(Colour::from_rgba(0xFFFF_FFFF), "Found you!");
} else {
    log::warn!("Player {player_id} is no longer connected");
}

match parse_amount("/pay 10 500") {
    Ok(amount) => log::info!("Paying {amount}"),
    Err(err) => log::warn!("Invalid command input: {err}"),
}
```

---

## 4. `struct`, `impl`, `enum` & `match`

Model your game state cleanly with structs and enums:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Citizen,
    Police,
    Admin,
}

struct PlayerData {
    money: i32,
    role: Role,
}

impl PlayerData {
    fn new() -> Self {
        Self { money: 1_000, role: Role::Citizen }
    }

    fn can_kick(&self) -> bool {
        matches!(self.role, Role::Admin)
    }
}
```

`match` forces exhaustive handling of every enum variant, eliminating whole classes of forgotten-state bugs.

---

## 5. Modules (`mod`, `use`, `pub`)

Split features into focused files instead of putting everything into `lib.rs`:

```text
src/
├── lib.rs         # entry point + plugin/observer wiring
├── auth.rs        # login / session tracking
├── economy.rs     # money / shops
└── commands.rs    # chat commands
```

```rust
mod auth;
mod economy;
mod commands;

use auth::AuthPlugin;
use economy::EconomyPlugin;
```

Prefix items with `pub` to expose them to other modules.

---

## 6. Closures (`move || { ... }`) & Threads

When offloading work to a background thread or queueing a main-thread callback, closures use `move` to take ownership of captured values:

```rust
let token = sessions().begin_session(player.get_id());

std::thread::spawn(move || {
    // Heavy I/O (DB / HTTP) on a worker thread
    let balance = 5_000;

    // Schedule the game-state update on the next main tick
    queue_api_call(Box::new(move || {
        if !sessions().is_valid(token) {
            return;
        }
        log::info!("Player {} balance = {balance}", token.player_id);
    }));
});
```

---

## 7. `OnceLock`, `Arc` & `Mutex`

- **`OnceLock<T>`**: Thread-safe one-time global initialization (great for `PlayerSessionTracker`).
- **`Arc<T>`**: Reference-counted shared ownership across threads.
- **`Mutex<T>`**: Mutual exclusion for cross-thread shared state (never hold a lock for long on the main tick).

Because Bevy ECS in `omprs` runs **single-threaded**, store ordinary game state in Bevy `Resource` or `Component` types instead of wrapping everything in `Arc<Mutex<...>>`.

Next: [03. Bevy ECS 0.18.1 Guide](03-bevy-ecs-guide.md)
