# Async & Heavy I/O Guide

Never perform blocking HTTP requests, database queries, or large file I/O directly inside an open.mp event observer or Bevy system—blocking the main thread freezes the entire server.

## Pattern: Worker Thread + `queue_api_call` + `PlayerSessionTracker`

1. Capture a `SessionToken` when the player connects (`on_player_connect`).
2. Spawn a worker thread for blocking I/O.
3. Send the result back to the main thread via `queue_api_call` (or `queue_world_call` for Bevy `World` access).
4. Re-check `sessions().is_valid(token)` before touching player state so a disconnected/reused `player_id` never receives stale data.

```rust
use omprs::prelude::*;
use omprs_core::runtime::{PlayerSessionTracker, queue_api_call, queue_world_call};
use std::sync::OnceLock;

fn sessions() -> &'static PlayerSessionTracker {
    static TRACKER: OnceLock<PlayerSessionTracker> = OnceLock::new();
    TRACKER.get_or_init(PlayerSessionTracker::new)
}

fn on_connect(trigger: On<PlayerConnectEvent>) {
    let token = sessions().begin_session(trigger.player.get_id());

    std::thread::spawn(move || {
        // Blocking HTTP / DB work happens off the main tick thread:
        let score = 42_i32;

        queue_api_call(Box::new(move || {
            if !sessions().is_valid(token) {
                return; // Player left or ID was reused
            }
            log::info!("Loaded score={score} for player {}", token.player_id);
        }));
    });
}

fn on_disconnect(trigger: On<PlayerDisconnectEvent>) {
    sessions().end_session(trigger.player.get_id());
}

fn enqueue_ecs_update() {
    queue_world_call(Box::new(|world| {
        let _ = world; // Insert resources or trigger Bevy events on main thread
    }));
}
```

## Tuning `API_QUEUE` Budget & Backpressure

By default, `OMPRS_OnTick` executes up to **64** queued callbacks per tick and logs a warning once queue depth reaches **1024**.

```rust
use omprs_core::runtime::{api_queue_len, set_api_queue_budget, set_api_queue_warn_threshold};

set_api_queue_budget(128);
set_api_queue_warn_threshold(2048);
log::info!("Pending callbacks: {}", api_queue_len());
```

*(Minimum budget and threshold are clamped to `1`.)*
