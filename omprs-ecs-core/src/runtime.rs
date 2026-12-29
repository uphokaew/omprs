//! Bevy Runtime, Tick Timing, Panic Isolation & High-Level Async Task Helpers.
use crate::events::Events;
use crate::players::Player;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
    sync::{
        LazyLock, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

/// Default max callbacks drained from `API_QUEUE` per `OMPRS_ECS_OnTick`.
pub const DEFAULT_API_QUEUE_BUDGET: usize = 64;

/// Default backpressure warning threshold for `API_QUEUE`.
pub const DEFAULT_API_QUEUE_WARN_THRESHOLD: usize = 1024;

/// Default slow-tick warning threshold in microseconds (10ms).
pub const DEFAULT_SLOW_TICK_WARN_US: u64 = 10_000;

static API_QUEUE_BUDGET: AtomicUsize = AtomicUsize::new(DEFAULT_API_QUEUE_BUDGET);
static API_QUEUE_WARN_THRESHOLD: AtomicUsize = AtomicUsize::new(DEFAULT_API_QUEUE_WARN_THRESHOLD);
static API_QUEUE_BACKPRESSURE_WARNED: AtomicBool = AtomicBool::new(false);

static SLOW_TICK_WARN_US: AtomicU64 = AtomicU64::new(DEFAULT_SLOW_TICK_WARN_US);
static LAST_TICK_US: AtomicU64 = AtomicU64::new(0);
static MAX_TICK_US: AtomicU64 = AtomicU64::new(0);
static TICK_COUNT: AtomicU64 = AtomicU64::new(0);

/// Thread-safe callback queue executed on the open.mp main thread during `OMPRS_ECS_OnTick`.
pub static API_QUEUE: Mutex<VecDeque<Box<dyn FnOnce() + Send>>> = Mutex::new(VecDeque::new());

static DEFAULT_SESSION_TRACKER: LazyLock<PlayerSessionTracker> =
    LazyLock::new(PlayerSessionTracker::new);

pub fn set_api_queue_budget(budget: usize) {
    API_QUEUE_BUDGET.store(budget.max(1), Ordering::Relaxed);
}

#[must_use]
pub fn api_queue_budget() -> usize {
    API_QUEUE_BUDGET.load(Ordering::Relaxed)
}

pub fn set_api_queue_warn_threshold(threshold: usize) {
    API_QUEUE_WARN_THRESHOLD.store(threshold.max(1), Ordering::Relaxed);
}

#[must_use]
pub fn api_queue_len() -> usize {
    API_QUEUE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len()
}

/// Configures the slow-tick warning threshold in milliseconds (min `1ms`).
///
/// # Examples
///
/// ```
/// omprs_ecs_core::runtime::set_slow_tick_warn_ms(16);
/// ```
pub fn set_slow_tick_warn_ms(ms: u64) {
    SLOW_TICK_WARN_US.store(ms.max(1).saturating_mul(1_000), Ordering::Relaxed);
}

/// Snapshot of `OMPRS_ECS_OnTick` execution metrics for lightweight profiling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TickStats {
    pub last_tick_us: u64,
    pub max_tick_us: u64,
    pub tick_count: u64,
}

/// Returns the latest `OMPRS_ECS_OnTick` timing snapshot.
///
/// # Examples
///
/// ```
/// let stats = omprs_ecs_core::runtime::tick_stats();
/// assert!(stats.max_tick_us >= stats.last_tick_us);
/// ```
#[must_use]
pub fn tick_stats() -> TickStats {
    TickStats {
        last_tick_us: LAST_TICK_US.load(Ordering::Relaxed),
        max_tick_us: MAX_TICK_US.load(Ordering::Relaxed),
        tick_count: TICK_COUNT.load(Ordering::Relaxed),
    }
}

#[doc(hidden)]
pub fn record_tick_duration_us(duration_us: u64) {
    LAST_TICK_US.store(duration_us, Ordering::Relaxed);
    MAX_TICK_US.fetch_max(duration_us, Ordering::Relaxed);
    TICK_COUNT.fetch_add(1, Ordering::Relaxed);

    let warn_us = SLOW_TICK_WARN_US.load(Ordering::Relaxed);
    if duration_us >= warn_us {
        log::warn!(
            "Slow OMPRS_ECS_OnTick: {:.2}ms (threshold: {:.2}ms)",
            (duration_us as f64) / 1_000.0,
            (warn_us as f64) / 1_000.0
        );
    }
}

thread_local! {
    /// Main-thread Bevy `App` container.
    pub static BEVY_APP: RefCell<Option<bevy_app::App>> = const { RefCell::new(None) };

    /// Registered script dispatchers (main thread only).
    pub static Runtime: RefCell<Vec<Rc<RefCell<dyn Events + 'static>>>> = RefCell::new(Vec::new());

    /// Reusable drain buffer to avoid allocating a `Vec` on every `OMPRS_ECS_OnTick`.
    static API_QUEUE_SCRATCH: RefCell<Vec<Box<dyn FnOnce() + Send>>> = const { RefCell::new(Vec::new()) };

    #[doc(hidden)]
    pub static __terminate_event_chain: Cell<bool> = const { Cell::new(false) };
}

/// Optional throttle for the Bevy `Update` schedule (milliseconds).
/// `0` runs on every open.mp tick; e.g. `50` runs at ~20Hz.
///
/// # Examples
///
/// ```
/// let cfg = omprs_ecs_core::runtime::BevyTickConfig::from_millis(50);
/// assert_eq!(cfg.throttle_ms, 50);
/// ```
#[derive(bevy_ecs::prelude::Resource, Debug, Clone, Copy)]
pub struct BevyTickConfig {
    pub throttle_ms: i32,
}

impl BevyTickConfig {
    #[must_use]
    pub fn from_millis(ms: i32) -> Self {
        Self { throttle_ms: ms }
    }
}

/// ECS-friendly frame delta updated once per `OMPRS_ECS_OnTick` from open.mp's `elapsed_us`.
/// Eliminates repeated `Instant::now()` syscalls inside gameplay systems.
///
/// # Examples
///
/// ```
/// let dt = omprs_ecs_core::runtime::DeltaTime::from_micros(50_000);
/// assert_eq!(dt.as_millis(), 50);
/// assert!(omprs_ecs_core::runtime::DeltaTime::from_micros(-10).elapsed_us == 0);
/// ```
#[derive(bevy_ecs::prelude::Resource, Debug, Clone, Copy, Default)]
pub struct DeltaTime {
    pub delta: Duration,
    pub elapsed_us: i64,
}

impl DeltaTime {
    #[must_use]
    pub fn from_micros(us: i64) -> Self {
        let clamped = us.max(0);
        Self {
            delta: Duration::from_micros(clamped as u64),
            elapsed_us: clamped,
        }
    }

    #[inline]
    #[must_use]
    pub fn as_secs_f32(&self) -> f32 {
        self.delta.as_secs_f32()
    }

    #[inline]
    #[must_use]
    pub fn as_secs_f64(&self) -> f64 {
        self.delta.as_secs_f64()
    }

    #[inline]
    #[must_use]
    pub fn as_millis(&self) -> u128 {
        self.delta.as_millis()
    }
}

/// Lightweight timer driven by `Res<DeltaTime>` (no syscalls, no heap allocations).
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use omprs_ecs_core::runtime::TickTimer;
///
/// let mut timer = TickTimer::repeating(Duration::from_millis(100));
/// assert!(!timer.tick(Duration::from_millis(60)));
/// assert!(timer.tick(Duration::from_millis(50)));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TickTimer {
    elapsed: Duration,
    interval: Duration,
    repeating: bool,
    finished: bool,
}

impl TickTimer {
    #[must_use]
    pub fn repeating(interval: Duration) -> Self {
        Self {
            elapsed: Duration::ZERO,
            interval,
            repeating: true,
            finished: false,
        }
    }

    #[must_use]
    pub fn once(interval: Duration) -> Self {
        Self {
            elapsed: Duration::ZERO,
            interval,
            repeating: false,
            finished: false,
        }
    }

    /// Advances the timer by `delta` and returns `true` when it fires.
    pub fn tick(&mut self, delta: Duration) -> bool {
        if self.finished {
            return false;
        }
        self.elapsed = self.elapsed.saturating_add(delta);
        if self.elapsed >= self.interval {
            if self.repeating && !self.interval.is_zero() {
                let rem_ns = self.elapsed.as_nanos() % self.interval.as_nanos();
                self.elapsed = Duration::from_nanos(rem_ns as u64);
            } else {
                self.elapsed = self.interval;
                self.finished = true;
            }
            true
        } else {
            false
        }
    }

    pub fn reset(&mut self) {
        self.elapsed = Duration::ZERO;
        self.finished = false;
    }

    #[must_use]
    pub fn progress(&self) -> f32 {
        if self.interval.is_zero() {
            return 1.0;
        }
        (self.elapsed.as_secs_f32() / self.interval.as_secs_f32()).clamp(0.0, 1.0)
    }
}

fn check_backpressure(len: usize) {
    let threshold = API_QUEUE_WARN_THRESHOLD.load(Ordering::Relaxed);
    if len >= threshold {
        if !API_QUEUE_BACKPRESSURE_WARNED.swap(true, Ordering::Relaxed) {
            log::warn!(
                "API_QUEUE backpressure: {len} queued callbacks (threshold: {threshold}). Consider increasing api_queue_budget or throttling producers."
            );
        }
    } else if len < threshold / 2 {
        API_QUEUE_BACKPRESSURE_WARNED.store(false, Ordering::Relaxed);
    }
}

/// Enqueues one callback to run on the open.mp main thread on the next `OMPRS_ECS_OnTick`.
pub fn queue_api_call(callback: Box<dyn FnOnce() + Send>) {
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    queue.push_back(callback);
    let len = queue.len();
    drop(queue);
    check_backpressure(len);
}

/// Batch-enqueues multiple callbacks under a single `Mutex` lock.
pub fn queue_api_calls<I>(callbacks: I)
where
    I: IntoIterator<Item = Box<dyn FnOnce() + Send>>,
{
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    queue.extend(callbacks);
    let len = queue.len();
    drop(queue);
    check_backpressure(len);
}

/// Runs `f` on the next `OMPRS_ECS_OnTick` on the open.mp main thread (no `Box::new` needed).
/// Use inside observers when calling APIs that synchronously trigger another callback
/// (e.g. `player.spawn()`, `player.kick()`, `npc.put_in_vehicle()`).
///
/// # Examples
///
/// ```ignore
/// omprs_ecs::defer(move || {
///     player.spawn();
/// });
/// ```
pub fn defer<F>(f: F)
where
    F: FnOnce() + Send + 'static,
{
    queue_api_call(Box::new(f));
}

/// Runs `f` with mutable access to the Bevy ECS `World` on the next `OMPRS_ECS_OnTick`.
///
/// # Examples
///
/// ```ignore
/// omprs_ecs::defer_world(|world| {
///     world.spawn_empty();
/// });
/// ```
pub fn defer_world<F>(f: F)
where
    F: FnOnce(&mut bevy_ecs::world::World) + Send + 'static,
{
    queue_world_call(Box::new(f));
}

/// Enqueues a closure with mutable access to the Bevy ECS `World` on the next `OMPRS_ECS_OnTick`.
pub fn queue_world_call(callback: Box<dyn FnOnce(&mut bevy_ecs::world::World) + Send>) {
    queue_api_call(Box::new(move || {
        BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                callback(app.world_mut());
            } else {
                log::warn!("queue_world_call dropped because BEVY_APP is not registered.");
            }
        });
    }));
}

/// Default bounded worker pool size for `spawn_task` / `spawn_player_task`.
pub const DEFAULT_WORKER_POOL_SIZE: usize = 2;

static WORKER_POOL_SIZE: AtomicUsize = AtomicUsize::new(DEFAULT_WORKER_POOL_SIZE);
static PENDING_WORKER_TASKS: AtomicUsize = AtomicUsize::new(0);

struct WorkerPool {
    tx: std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>,
}

static WORKER_POOL: LazyLock<WorkerPool> = LazyLock::new(|| {
    let size = WORKER_POOL_SIZE.load(Ordering::Relaxed).clamp(1, 16);
    let (tx, rx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
    let rx = std::sync::Arc::new(Mutex::new(rx));

    for idx in 0..size {
        let rx_clone = std::sync::Arc::clone(&rx);
        let spawned = std::thread::Builder::new()
            .name(format!("omprs_ecs-worker-{idx}"))
            .spawn(move || {
                loop {
                    let job = {
                        let guard = rx_clone.lock().unwrap_or_else(PoisonError::into_inner);
                        guard.recv()
                    };
                    match job {
                        Ok(task) => {
                            let res = catch_unwind(AssertUnwindSafe(task));
                            PENDING_WORKER_TASKS.fetch_sub(1, Ordering::Relaxed);
                            if res.is_err() {
                                log::error!("omprs_ecs worker-{idx} task panicked; worker kept alive.");
                            }
                        }
                        Err(_) => break, // channel closed
                    }
                }
            });
        if let Err(err) = spawned {
            log::error!("Failed to start omprs_ecs worker-{idx}: {err}");
        }
    }

    WorkerPool { tx }
});

/// Sets the worker pool size (1..=16). Must be called before the first `spawn_task`.
///
/// # Examples
///
/// ```
/// omprs_ecs_core::runtime::set_worker_pool_size(4);
/// ```
pub fn set_worker_pool_size(size: usize) {
    WORKER_POOL_SIZE.store(size.clamp(1, 16), Ordering::Relaxed);
}

/// Number of background tasks currently queued or running in the worker pool.
#[must_use]
pub fn pending_worker_tasks() -> usize {
    PENDING_WORKER_TASKS.load(Ordering::Relaxed)
}

/// High-level async helper: runs `work` on the bounded worker pool and delivers
/// its result to `on_done` on the open.mp main thread with `&mut World`.
///
/// # Examples
///
/// ```ignore
/// omprs_ecs::spawn_task(
///     || 42,
///     |_world, value| log::info!("Computed: {value}"),
/// );
/// ```
pub fn spawn_task<R, W, C>(work: W, on_done: C)
where
    R: Send + 'static,
    W: FnOnce() -> R + Send + 'static,
    C: FnOnce(&mut bevy_ecs::world::World, R) + Send + 'static,
{
    PENDING_WORKER_TASKS.fetch_add(1, Ordering::Relaxed);
    let job: Box<dyn FnOnce() + Send> = Box::new(move || {
        let result = catch_unwind(AssertUnwindSafe(work));
        match result {
            Ok(value) => {
                queue_world_call(Box::new(move |world| {
                    on_done(world, value);
                }));
            }
            Err(_) => {
                log::error!("omprs_ecs::spawn_task worker panicked; result dropped.");
            }
        }
    });
    if WORKER_POOL.tx.send(job).is_err() {
        PENDING_WORKER_TASKS.fetch_sub(1, Ordering::Relaxed);
        log::error!("omprs_ecs worker pool is closed; task dropped.");
    }
}

/// High-level player-scoped async helper: automatically captures a `SessionToken`
/// before spawning `work` and skips `on_done` if the player disconnected or their
/// `player_id` was reused while `work` was running.
///
/// # Examples
///
/// ```ignore
/// omprs_ecs::spawn_player_task(
///     player,
///     || load_account_name(),
///     |_world, player, name| {
///         log::info!("Loaded {name} for id={}", player.get_id());
///     },
/// );
/// ```
pub fn spawn_player_task<R, W, C>(player: Player, work: W, on_done: C)
where
    R: Send + 'static,
    W: FnOnce() -> R + Send + 'static,
    C: FnOnce(&mut bevy_ecs::world::World, Player, R) + Send + 'static,
{
    let pid = player.get_id();
    let token = DEFAULT_SESSION_TRACKER
        .current(pid)
        .unwrap_or_else(|| DEFAULT_SESSION_TRACKER.begin_session(pid));

    spawn_task(work, move |world, value| {
        if !DEFAULT_SESSION_TRACKER.is_valid(token) {
            log::debug!("Dropped stale player task result for id={pid}");
            return;
        }
        on_done(world, player, value);
    });
}

/// Drains up to `max_items` callbacks into `out` without reallocating when idle.
#[doc(hidden)]
pub fn drain_api_queue_into(out: &mut Vec<Box<dyn FnOnce() + Send>>, max_items: usize) {
    out.clear();
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    let count = queue.len().min(max_items);
    if count > 0 {
        out.extend(queue.drain(..count));
    }
}

/// Runs up to `api_queue_budget()` queued callbacks using a reusable thread-local buffer.
#[doc(hidden)]
pub fn run_api_queue_budgeted() {
    API_QUEUE_SCRATCH.with(|scratch| {
        let mut buf = scratch.borrow_mut();
        drain_api_queue_into(&mut buf, api_queue_budget());
        for callback in buf.drain(..) {
            catch_ffi_panic("API_QUEUE callback", (), callback);
        }
    });
}

/// Drains up to `max_items` callbacks into a new `Vec`.
#[doc(hidden)]
pub fn drain_api_queue_limited(max_items: usize) -> Vec<Box<dyn FnOnce() + Send>> {
    let mut out = Vec::new();
    drain_api_queue_into(&mut out, max_items);
    out
}

/// Drains all queued callbacks.
#[doc(hidden)]
pub fn drain_api_queue() -> Vec<Box<dyn FnOnce() + Send>> {
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    queue.drain(..).collect()
}

/// Graceful shutdown helper: executes remaining queued callbacks up to `max_rounds`.
///
/// # Examples
///
/// ```
/// let _ran = omprs_ecs_core::runtime::flush_api_queue(4);
/// ```
pub fn flush_api_queue(max_rounds: usize) -> usize {
    let mut executed = 0usize;
    let mut buf = Vec::new();
    for _ in 0..max_rounds.max(1) {
        drain_api_queue_into(&mut buf, usize::MAX);
        if buf.is_empty() {
            break;
        }
        executed += buf.len();
        for callback in buf.drain(..) {
            catch_ffi_panic("flush_api_queue callback", (), callback);
        }
    }
    executed
}

/// Isolates Rust panics at `extern "C"` boundaries so they never unwind across C ABI.
pub fn catch_ffi_panic<T, F>(label: &'static str, default: T, f: F) -> T
where
    F: FnOnce() -> T,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(val) => val,
        Err(_) => {
            log::error!("Panic caught inside FFI callback '{label}'; returning default.");
            default
        }
    }
}

/// Registers the Bevy `App` and attaches `BevyEventDispatcher`.
pub fn register_app(app: bevy_app::App) {
    BEVY_APP.with_borrow_mut(|slot| {
        *slot = Some(app);
    });

    Runtime.with(|runtime| {
        let mut rt = runtime.borrow_mut();
        rt.push(Rc::new(RefCell::new(
            crate::bevy::BevyEventDispatcher::new(),
        )));
    });
}

/// Dispatches a callback to registered modules without cloning `Vec` in the common 1-module case.
pub fn each_module<F>(mut f: F) -> Option<bool>
where
    F: FnMut(&mut dyn Events) -> Option<bool>,
{
    let single = Runtime.with(|runtime| {
        let rt = runtime.borrow();
        if rt.len() == 1 {
            Some(Rc::clone(&rt[0]))
        } else {
            None
        }
    });

    if let Some(module) = single {
        if let Ok(mut events) = module.try_borrow_mut() {
            let result = f(&mut *events);
            __terminate_event_chain.with(|t| t.set(false));
            return result;
        }
        log::warn!(
            "Re-entrancy detected! A module tried to dispatch an event while currently processing one. Execution skipped."
        );
        return None;
    }

    let mut result = None;
    let modules = Runtime.with(|runtime| runtime.borrow().clone());

    'outer: for module in modules.iter() {
        if let Ok(mut events) = module.try_borrow_mut() {
            result = f(&mut *events);

            if result.is_some() {
                let should_break = __terminate_event_chain.with(|terminate| {
                    if terminate.get() {
                        terminate.set(false);
                        true
                    } else {
                        false
                    }
                });

                if should_break {
                    break 'outer;
                }
            }
        } else {
            log::warn!(
                "Re-entrancy detected! A module tried to dispatch an event while currently processing one. Execution skipped."
            );
        }
    }
    result
}

/// Called internally on `OMPRS_ECS_OnPlayerConnect` so `spawn_player_task` works automatically.
#[doc(hidden)]
pub fn begin_player_session(player_id: i32) -> SessionToken {
    DEFAULT_SESSION_TRACKER.begin_session(player_id)
}

/// Called internally on `OMPRS_ECS_OnPlayerDisconnect`.
#[doc(hidden)]
pub fn end_player_session(player_id: i32) {
    DEFAULT_SESSION_TRACKER.end_session(player_id);
}

/// Generation-tagged player session token protecting async work from reused `player_id`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionToken {
    pub player_id: i32,
    pub generation: u64,
}

/// Thread-safe session/generation tracker.
///
/// # Examples
///
/// ```
/// use omprs_ecs_core::runtime::PlayerSessionTracker;
///
/// let tracker = PlayerSessionTracker::new();
/// let t1 = tracker.begin_session(7);
/// assert!(tracker.is_valid(t1));
/// tracker.end_session(7);
/// let t2 = tracker.begin_session(7);
/// assert!(!tracker.is_valid(t1));
/// assert!(tracker.is_valid(t2));
/// ```
#[derive(Debug, Default)]
pub struct PlayerSessionTracker {
    next_generation: AtomicU64,
    active: Mutex<HashMap<i32, u64>>,
}

impl PlayerSessionTracker {
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_generation: AtomicU64::new(1),
            active: Mutex::new(HashMap::new()),
        }
    }

    pub fn begin_session(&self, player_id: i32) -> SessionToken {
        let generation = self.next_generation.fetch_add(1, Ordering::Relaxed);
        let mut active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.insert(player_id, generation);
        SessionToken {
            player_id,
            generation,
        }
    }

    pub fn end_session(&self, player_id: i32) {
        let mut active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.remove(&player_id);
    }

    #[must_use]
    pub fn current(&self, player_id: i32) -> Option<SessionToken> {
        let active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.get(&player_id).copied().map(|generation| SessionToken {
            player_id,
            generation,
        })
    }

    #[must_use]
    pub fn is_valid(&self, token: SessionToken) -> bool {
        let active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.get(&token.player_id).copied() == Some(token.generation)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_API_QUEUE_BUDGET, DeltaTime, PlayerSessionTracker, TickTimer, api_queue_budget,
        catch_ffi_panic, drain_api_queue, drain_api_queue_limited, flush_api_queue,
        queue_api_call, queue_api_calls, set_api_queue_budget,
    };
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::time::Duration;

    #[test]
    fn api_queue_respects_limit() {
        let _ = drain_api_queue();
        let count = Arc::new(AtomicUsize::new(0));
        for _ in 0..5 {
            let c = Arc::clone(&count);
            queue_api_call(Box::new(move || {
                c.fetch_add(1, Ordering::SeqCst);
            }));
        }

        let batch = drain_api_queue_limited(2);
        assert_eq!(batch.len(), 2);
        for cb in batch {
            cb();
        }
        assert_eq!(count.load(Ordering::SeqCst), 2);

        let rest = drain_api_queue();
        assert_eq!(rest.len(), 3);
        for cb in rest {
            cb();
        }
        assert_eq!(count.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn batch_enqueue_and_flush_execute_all() {
        let _ = drain_api_queue();
        let count = Arc::new(AtomicUsize::new(0));
        let jobs: Vec<Box<dyn FnOnce() + Send>> = (0..4)
            .map(|_| {
                let c = Arc::clone(&count);
                Box::new(move || {
                    c.fetch_add(1, Ordering::SeqCst);
                }) as Box<dyn FnOnce() + Send>
            })
            .collect();
        queue_api_calls(jobs);
        let ran = flush_api_queue(2);
        assert_eq!(ran, 4);
        assert_eq!(count.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn api_queue_budget_setter_clamps_to_at_least_one() {
        let prev = api_queue_budget();
        set_api_queue_budget(0);
        assert_eq!(api_queue_budget(), 1);
        set_api_queue_budget(128);
        assert_eq!(api_queue_budget(), 128);
        set_api_queue_budget(prev.max(DEFAULT_API_QUEUE_BUDGET));
    }

    #[test]
    fn session_tracker_rejects_reused_player_id() {
        let tracker = PlayerSessionTracker::new();
        let first = tracker.begin_session(7);
        assert!(tracker.is_valid(first));
        assert_eq!(tracker.current(7), Some(first));

        tracker.end_session(7);
        assert!(!tracker.is_valid(first));
        assert_eq!(tracker.current(7), None);

        let second = tracker.begin_session(7);
        assert!(!tracker.is_valid(first));
        assert!(tracker.is_valid(second));
        assert_ne!(first.generation, second.generation);
    }

    #[test]
    fn tick_timer_repeating_and_once() {
        let mut rep = TickTimer::repeating(Duration::from_millis(100));
        assert!(!rep.tick(Duration::from_millis(60)));
        assert!(rep.tick(Duration::from_millis(55))); // fires with 15ms remainder kept
        assert!(!rep.tick(Duration::from_millis(80)));
        assert!(rep.tick(Duration::from_millis(10))); // 15 + 80 + 10 = 105ms

        let mut once = TickTimer::once(Duration::from_millis(50));
        assert!(once.tick(Duration::from_millis(50)));
        assert!(!once.tick(Duration::from_millis(50)));
        once.reset();
        assert!(once.tick(Duration::from_millis(50)));
    }

    #[test]
    fn delta_time_clamps_negative_values() {
        let dt = DeltaTime::from_micros(-500);
        assert_eq!(dt.elapsed_us, 0);
        let dt2 = DeltaTime::from_micros(25_000);
        assert_eq!(dt2.as_millis(), 25);
    }

    #[test]
    fn catch_ffi_panic_returns_default() {
        let out = catch_ffi_panic("test_panic", 42, || -> i32 {
            panic!("boom");
        });
        assert_eq!(out, 42);
    }

    #[test]
    fn worker_pool_executes_and_drains_to_api_queue() {
        let _ = drain_api_queue();
        let (tx, rx) = std::sync::mpsc::channel();
        super::spawn_task(
            move || 21 * 2,
            move |_world, val| {
                let _ = tx.send(val);
            },
        );
        // Wait briefly for the worker thread to enqueue onto API_QUEUE.
        for _ in 0..50 {
            if super::pending_worker_tasks() == 0 && super::api_queue_len() > 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(super::pending_worker_tasks(), 0);
        // Clear queued world call so this test never touches global BEVY_APP state.
        let _ = drain_api_queue();
        drop(rx);
    }
}
