//! Gamemode runtime helpers, ECS timers, tick profiler & high-level async tasks.
pub use omprs_ecs_core::runtime::{
    BEVY_APP, DeltaTime, PlayerSessionTracker, Runtime, SessionToken, TickStats, TickTimer,
    api_queue_budget, api_queue_len, begin_player_session, catch_ffi_panic, defer, defer_world, end_player_session,
    flush_api_queue, pending_worker_tasks, queue_api_call, queue_api_calls, queue_world_call, register_app,
    set_api_queue_budget, set_api_queue_warn_threshold, set_slow_tick_warn_ms, set_worker_pool_size, spawn_player_task,
    spawn_task, tick_stats,
};

/// Registers one or more legacy `Events` modules into the runtime.
#[macro_export]
macro_rules! register {
    ($($name:expr),+ $(,)?) => {
        {
            $crate::runtime::Runtime.with(|runtime| {
                let mut rt = runtime.borrow_mut();
                $(
                    let obj = std::rc::Rc::new(std::cell::RefCell::new($name));
                    rt.push(obj);
                )+
            });
        }
    };
}
