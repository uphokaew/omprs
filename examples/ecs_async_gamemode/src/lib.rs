//! Pure-ECS async gamemode skeleton demonstrating `omprs-ecs` v2 runtime features:
//! - Modular Bevy `Plugin` composition (`PlayerPlugin`, `ProfilerPlugin`).
//! - Per-player ECS entities indexed by `PlayerIndex`.
//! - `spawn_player_task` offloading blocking work onto the bounded worker pool with
//!   automatic `SessionToken` protection against disconnect / ID reuse.
//! - `defer` and `defer_world` for safe post-observer mutations.
//! - `Res<DeltaTime>` + `TickTimer` for zero-syscall periodic systems.
//! - `tick_stats()` and `set_slow_tick_warn_ms()` for runtime diagnostics.

use omprs_ecs::prelude::*;
use omprs_ecs::runtime::{
    DeltaTime, TickTimer, defer, defer_world, pending_worker_tasks, set_slow_tick_warn_ms,
    set_worker_pool_size, spawn_player_task, tick_stats,
};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Component, Clone, Copy)]
struct PlayerHandle(#[allow(dead_code)] Player);

#[derive(Component)]
struct AccountData {
    display_name: String,
    level: u32,
}

#[derive(Component)]
struct LoadingAccount;

/// O(1) lookup table mapping open.mp player IDs to Bevy `Entity` handles.
#[derive(Resource, Default)]
struct PlayerIndex {
    by_id: HashMap<i32, Entity>,
}

/// Periodically logs runtime health using `Res<DeltaTime>` (no `Instant::now()`).
#[derive(Resource)]
struct HealthLogTimer(TickTimer);

impl Default for HealthLogTimer {
    fn default() -> Self {
        Self(TickTimer::repeating(Duration::from_secs(60)))
    }
}

struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerIndex>()
            .add_observer(on_player_connect)
            .add_observer(on_player_disconnect)
            .add_observer(on_player_command);
    }
}

struct ProfilerPlugin;

impl Plugin for ProfilerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HealthLogTimer>()
            .add_systems(Update, log_runtime_health);
    }
}

fn log_runtime_health(
    dt: Res<DeltaTime>,
    mut timer: ResMut<HealthLogTimer>,
    players: Query<(), With<PlayerHandle>>,
) {
    if timer.0.tick(dt.delta) {
        let stats = tick_stats();
        log::info!(
            "Health | players={} pending_tasks={} tick_last={}us tick_max={}us ticks={}",
            players.iter().count(),
            pending_worker_tasks(),
            stats.last_tick_us,
            stats.max_tick_us,
            stats.tick_count
        );
    }
}

fn on_player_connect(
    trigger: On<PlayerConnectEvent>,
    mut commands: Commands,
    mut index: ResMut<PlayerIndex>,
) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }

    let pid = player.get_id();
    let entity = commands.spawn((PlayerHandle(player), LoadingAccount)).id();
    index.by_id.insert(pid, entity);

    // Simulated blocking database fetch running on the bounded worker pool.
    // `spawn_player_task` automatically drops the result if the player disconnects
    // or their numeric ID is reused before the task completes.
    let initial_name = format!("Player_{pid}");
    spawn_player_task(
        player,
        move || {
            std::thread::sleep(Duration::from_millis(50));
            (initial_name, 1u32)
        },
        move |world, player, (display_name, level)| {
            let target_entity = world
                .get_resource::<PlayerIndex>()
                .and_then(|idx| idx.by_id.get(&player.get_id()).copied());

            if let Some(entity) = target_entity {
                world
                    .entity_mut(entity)
                    .remove::<LoadingAccount>()
                    .insert(AccountData { display_name, level });

                let _ = player.send_client_message(
                    Colour::from_rgba(0x55FF55FF),
                    "Account loaded asynchronously.",
                );
            }
        },
    );
}

fn on_player_disconnect(
    trigger: On<PlayerDisconnectEvent>,
    mut commands: Commands,
    mut index: ResMut<PlayerIndex>,
) {
    let pid = trigger.player.get_id();
    if let Some(entity) = index.by_id.remove(&pid) {
        commands.entity(entity).despawn();
    }
}

fn on_player_command(
    trigger: On<PlayerCommandTextEvent>,
    index: Res<PlayerIndex>,
    accounts: Query<&AccountData>,
    loading: Query<(), With<LoadingAccount>>,
) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }

    match trigger.message.as_str() {
        "/stats" => {
            trigger.handled.set(true);
            let Some(&entity) = index.by_id.get(&player.get_id()) else {
                return;
            };
            if loading.get(entity).is_ok() {
                let _ = player.send_client_message(
                    Colour::from_rgba(0xFFCC44FF),
                    "Account is still loading...",
                );
                return;
            }
            if let Ok(acc) = accounts.get(entity) {
                let _ = player.send_client_message(
                    Colour::from_rgba(0x88CCFFFF),
                    &format!("{} | Level {}", acc.display_name, acc.level),
                );
            }
        }
        "/defer" => {
            trigger.handled.set(true);
            // Example of safely deferring a main-thread C-API call and a World mutation.
            defer(move || {
                let _ = player.send_client_message(
                    Colour::from_rgba(0xAAFFAAFF),
                    "Executed on the next tick via omprs_ecs::defer.",
                );
            });
            defer_world(move |world| {
                if let Some(entity) = world
                    .get_resource::<PlayerIndex>()
                    .and_then(|idx| idx.by_id.get(&player.get_id()).copied())
                {
                    if let Some(mut acc) = world.get_mut::<AccountData>(entity) {
                        acc.level += 1;
                    }
                }
            });
        }
        "/tickstats" => {
            trigger.handled.set(true);
            let stats = tick_stats();
            let _ = player.send_client_message(
                Colour::from_rgba(0xCCCCCCFF),
                &format!(
                    "Tick: last={}us max={}us count={} pending_tasks={}",
                    stats.last_tick_us,
                    stats.max_tick_us,
                    stats.tick_count,
                    pending_worker_tasks()
                ),
            );
        }
        _ => {}
    }
}

#[omprs_ecs::main(name = "ECS Async Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);
    set_worker_pool_size(2);
    set_slow_tick_warn_ms(10);

    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(50))
        .add_plugins((PlayerPlugin, ProfilerPlugin));
    register_app(app);

    log::info!("ECS Async Gamemode loaded. Commands: /stats, /defer, /tickstats");
}
