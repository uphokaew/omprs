# 04 · Runtime & Async API Reference

All runtime helpers are re-exported from `omprs_ecs::runtime` (and originate in `omprs_ecs_core::runtime`).

---

## Constants & Defaults

| Constant | Default Value | Description |
| :--- | :--- | :--- |
| `DEFAULT_API_QUEUE_BUDGET` | `64` | Maximum queued closures drained per tick by `run_api_queue_budgeted()`. |
| `DEFAULT_API_QUEUE_WARN_THRESHOLD` | `1024` | Queue depth threshold at which a backlog warning is logged. |
| `DEFAULT_SLOW_TICK_WARN_US` | `10_000` (10 ms) | Tick duration threshold at which a slow-tick warning is logged. |
| `DEFAULT_WORKER_POOL_SIZE` | `2` | Default number of background worker threads for `spawn_task` / `spawn_player_task`. |

---

## Main-Thread Deferral & `API_QUEUE`

Use these functions whenever you need to call open.mp C-APIs or mutate the Bevy `World` safely outside the current call frame (including from worker threads).

| Function | Signature | Purpose |
| :--- | :--- | :--- |
| `defer` | `pub fn defer<F>(f: F)` (`F: FnOnce() + Send + 'static`) | Enqueues a main-thread closure onto `API_QUEUE`. |
| `defer_world` | `pub fn defer_world<F>(f: F)` (`F: FnOnce(&mut World) + Send + 'static`) | Enqueues a closure that receives `&mut bevy_ecs::world::World` on the main thread. |
| `queue_api_call` | `pub fn queue_api_call(callback: Box<dyn FnOnce() + Send>)` | Low-level boxed variant of `defer`. |
| `queue_api_calls` | `pub fn queue_api_calls<I>(callbacks: I)` | Batch-enqueues multiple closures with a single mutex lock. |
| `queue_world_call` | `pub fn queue_world_call(callback: Box<dyn FnOnce(&mut World) + Send>)` | Low-level boxed variant of `defer_world`. |
| `flush_api_queue` | `pub fn flush_api_queue(max_rounds: usize) -> usize` | Drains up to `max_rounds` budgeted passes immediately (useful on shutdown or in tests). |
| `api_queue_len` | `pub fn api_queue_len() -> usize` | Returns the current number of pending queued callbacks. |
| `api_queue_budget` | `pub fn api_queue_budget() -> usize` | Returns the active per-tick drain budget. |
| `set_api_queue_budget` | `pub fn set_api_queue_budget(budget: usize)` | Sets the per-tick drain budget (clamped to at least `1`). |
| `set_api_queue_warn_threshold` | `pub fn set_api_queue_warn_threshold(threshold: usize)` | Sets the backlog warning threshold. |

### Example: Batching Calls & Mutating World

```rust
use omprs_ecs::prelude::*;
use omprs_ecs::runtime::{defer, defer_world, queue_api_calls};

// Single deferred C-API call
defer(move || {
    // Runs safely on the open.mp main thread
});

// Deferred Bevy World mutation
defer_world(|world| {
    let entity_count = world.entities().len();
    log::info!("Active ECS entities: {entity_count}");
});

// Batch multiple calls under a single lock acquisition
queue_api_calls(items.into_iter().map(|item| {
    Box::new(move || {
        // process item on main thread
    }) as Box<dyn FnOnce() + Send>
}));
```

---

## Background Worker Pool (`spawn_task` & `spawn_player_task`)

Never run blocking SQL queries, HTTP calls, or heavy file I/O on the open.mp main thread — doing so stalls every player's sync tick. Offload blocking work to the built-in worker pool:

| Function | Signature | Purpose |
| :--- | :--- | :--- |
| `set_worker_pool_size` | `pub fn set_worker_pool_size(size: usize)` | Configures the worker thread count (call during startup before spawning tasks). |
| `pending_worker_tasks` | `pub fn pending_worker_tasks() -> usize` | Returns the number of currently queued/running worker tasks. |
| `spawn_task` | `pub fn spawn_task<R, W, C>(work: W, on_done: C)` | Runs `work` on a worker thread, then schedules `on_done(result)` on the main thread via `API_QUEUE`. |
| `spawn_player_task` | `pub fn spawn_player_task<R, W, C>(player: Player, work: W, on_done: C)` | Like `spawn_task`, but automatically verifies the player's `SessionToken` so **stale results are dropped** if the player disconnected or their numeric ID was reused. |

### Example: Safe Async Player Lookup

```rust
use omprs_ecs::prelude::*;
use omprs_ecs::runtime::spawn_player_task;

fn load_profile(player: Player, account_name: String) {
    spawn_player_task(
        player,
        move || {
            // Runs on a background worker thread (safe to block on DB/HTTP/file I/O).
            std::thread::sleep(std::time::Duration::from_millis(25));
            format!("Loaded profile for {account_name}")
        },
        move |player, summary| {
            // Runs on the main thread ONLY if this exact player session is still connected.
            let _ = player.send_client_message(Colour::from_rgba(0x88FF88FF), &summary);
        },
    );
}
```

---

## Player Session Tracking (`SessionToken` & `PlayerSessionTracker`)

When a player disconnects and a new player joins shortly afterward, open.mp may **reuse the same numeric `player_id`**. `omprs-ecs` solves this ABA problem with monotonically increasing session generations:

- `begin_player_session(player_id: i32) -> SessionToken` — mints a fresh session token on connect.
- `end_player_session(player_id: i32)` — invalidates the active session token on disconnect.
- `PlayerSessionTracker` — underlying tracker struct used internally and in unit tests.
- `spawn_player_task` automatically captures and validates the `SessionToken` before invoking `on_done`.

---

## ECS Timers & Tick Configuration

| Type | Purpose |
| :--- | :--- |
| `BevyTickConfig` | Resource controlling how often the Bevy `Update` schedule runs (e.g. `BevyTickConfig::from_millis(50)`). |
| `DeltaTime` | Resource holding the clamped elapsed duration since the previous ECS tick (negative deltas are clamped to zero). |
| `TickTimer` | Lightweight repeating or one-shot timer driven by `DeltaTime` without calling `Instant::now()`. |

---

## Lightweight Tick Profiler (`TickStats`)

Monitor main-thread health in production with zero external dependencies:

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TickStats {
    pub last_tick_us: u64,
    pub max_tick_us: u64,
    pub tick_count: u64,
}
```

| Function | Signature | Purpose |
| :--- | :--- | :--- |
| `tick_stats` | `pub fn tick_stats() -> TickStats` | Returns the latest `OMPRS_ECS_OnTick` timing snapshot (microseconds). |
| `set_slow_tick_warn_ms` | `pub fn set_slow_tick_warn_ms(ms: u64)` | Updates the threshold for logging slow-tick warnings. |
| `record_tick_duration_us` | `pub fn record_tick_duration_us(duration_us: u64)` | Records a tick duration sample (used by the runtime and tests). |

---

## FFI Panic Guard & App Registration

- `register_app(app: bevy_app::App)` — registers the configured Bevy `App` on the server main thread (`BEVY_APP`).
- `catch_ffi_panic<T, F>(label: &'static str, default: T, f: F) -> T` — executes `f` inside `std::panic::catch_unwind`, logging a panic under `label` and returning `default` instead of unwinding across `extern "C"`.
