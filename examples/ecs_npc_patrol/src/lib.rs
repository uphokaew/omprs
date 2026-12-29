//! Pure-ECS NPC patrol example for `omprs-ecs`.
//!
//! Demonstrates how to manage open.mp NPCs as Bevy entities instead of a monolithic
//! `HashMap<i32, NpcData>` pool:
//! - Each NPC is an ECS `Entity` with `NpcHandle`, `PatrolRoute`, and `IdlePause`.
//! - `NpcIndex` maps open.mp numeric NPC IDs to `Entity` in O(1) for incoming observers.
//! - Movement transitions are triggered from observers via `omprs_ecs::defer` to avoid re-entrancy.
//! - Idle delays use `Res<DeltaTime>` + `TickTimer` (zero `Instant::now()` syscalls).

use omprs_ecs::prelude::*;
use omprs_ecs::runtime::{DeltaTime, TickTimer, defer, set_slow_tick_warn_ms, tick_stats};
use std::collections::HashMap;
use std::time::Duration;

const MOVE_TYPE_WALK: i32 = 2;
const WALK_SPEED: f32 = 1.6;
const STOP_RANGE: f32 = 0.5;
const PAUSE_SECS: f32 = 2.0;
const MAX_PATROL_NPCS: usize = 32;

const PERSHING_SQUARE_LOOP: &[Vector3] = &[
    Vector3 { x: 1479.0, y: -1710.0, z: 14.0 },
    Vector3 { x: 1505.0, y: -1710.0, z: 14.0 },
    Vector3 { x: 1505.0, y: -1680.0, z: 14.0 },
    Vector3 { x: 1479.0, y: -1680.0, z: 14.0 },
];

/// Wraps the raw open.mp NPC handle stored on an ECS entity.
#[derive(Component, Clone, Copy)]
struct NpcHandle {
    #[allow(dead_code)]
    #[allow(dead_code)]
    id: i32,
    npc: NPC,
}

/// Waypoint loop attached directly to each patrolling NPC entity.
#[derive(Component)]
struct PatrolRoute {
    waypoints: &'static [Vector3],
    next_index: usize,
}

impl PatrolRoute {
    fn next_point(&mut self) -> Vector3 {
        let point = self.waypoints[self.next_index];
        self.next_index = (self.next_index + 1) % self.waypoints.len();
        point
    }
}

/// Temporary pause component inserted while an NPC waits at a waypoint.
#[derive(Component)]
struct WaypointPause(TickTimer);

/// O(1) bridge index from open.mp NPC ID to Bevy `Entity`.
#[derive(Resource, Default)]
struct NpcIndex {
    by_id: HashMap<i32, Entity>,
    spawned_counter: u32,
}

struct NpcPatrolPlugin;

impl Plugin for NpcPatrolPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BevyTickConfig::from_millis(50))
            .init_resource::<NpcIndex>()
            .add_systems(Update, advance_paused_npcs)
            .add_observer(on_npc_spawn)
            .add_observer(on_npc_finish_move)
            .add_observer(on_npc_death)
            .add_observer(on_npc_destroy)
            .add_observer(on_player_command);
    }
}

/// Zero-syscall ECS system advancing only entities that currently carry `WaypointPause`.
fn advance_paused_npcs(
    mut commands: Commands,
    dt: Res<DeltaTime>,
    mut query: Query<(Entity, &NpcHandle, &mut PatrolRoute, &mut WaypointPause)>,
) {
    for (entity, handle, mut route, mut pause) in &mut query {
        if pause.0.tick(dt.delta) {
            commands.entity(entity).remove::<WaypointPause>();
            let target = route.next_point();
            let npc = handle.npc;
            defer(move || {
                npc.move_to(target.x, target.y, target.z, MOVE_TYPE_WALK, WALK_SPEED, STOP_RANGE);
            });
        }
    }
}

fn on_npc_spawn(
    trigger: On<NpcSpawnEvent>,
    index: Res<NpcIndex>,
    mut query: Query<&mut PatrolRoute>,
) {
    let npc = trigger.npc;
    let id = npc.get_id();
    let Some(&entity) = index.by_id.get(&id) else {
        return;
    };
    if let Ok(mut route) = query.get_mut(entity) {
        let start = route.waypoints[0];
        let target = route.next_point();
        defer(move || {
            npc.set_pos(start.x, start.y, start.z);
            npc.set_skin(280);
            npc.set_virtual_world(0);
            npc.set_interior(0);
            npc.move_to(target.x, target.y, target.z, MOVE_TYPE_WALK, WALK_SPEED, STOP_RANGE);
        });
    }
}

fn on_npc_finish_move(
    trigger: On<NpcFinishMoveEvent>,
    mut commands: Commands,
    index: Res<NpcIndex>,
) {
    let id = trigger.npc.get_id();
    if let Some(&entity) = index.by_id.get(&id) {
        commands
            .entity(entity)
            .insert(WaypointPause(TickTimer::once(Duration::from_secs_f32(PAUSE_SECS))));
    }
}

fn on_npc_death(
    trigger: On<NpcDeathEvent>,
    mut commands: Commands,
    mut index: ResMut<NpcIndex>,
) {
    let id = trigger.npc.get_id();
    if let Some(entity) = index.by_id.remove(&id) {
        commands.entity(entity).despawn();
    }
}

fn on_npc_destroy(
    trigger: On<NpcDestroyEvent>,
    mut commands: Commands,
    mut index: ResMut<NpcIndex>,
) {
    let id = trigger.npc.get_id();
    if let Some(entity) = index.by_id.remove(&id) {
        commands.entity(entity).despawn();
    }
}

fn on_player_command(
    trigger: On<PlayerCommandTextEvent>,
    mut commands: Commands,
    mut index: ResMut<NpcIndex>,
    npcs: Query<&NpcHandle>,
    paused: Query<(), With<WaypointPause>>,
) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }

    match trigger.message.as_str() {
        "/spawnnpc" => {
            trigger.handled.set(true);
            if index.by_id.len() >= MAX_PATROL_NPCS {
                let _ = player.send_client_message(
                    Colour::from_rgba(0xFFAA00FF),
                    "Max patrol NPCs reached.",
                );
                return;
            }
            let mut npc_id = -1;
            index.spawned_counter = index.spawned_counter.wrapping_add(1);
            let name = format!("Patrol_{}", index.spawned_counter);
            if let Some(npc) = NPC::create(&name, &mut npc_id) {
                let entity = commands
                    .spawn((
                        NpcHandle { id: npc_id, npc },
                        PatrolRoute {
                            waypoints: PERSHING_SQUARE_LOOP,
                            next_index: 0,
                        },
                    ))
                    .id();
                index.by_id.insert(npc_id, entity);
                defer(move || {
                    npc.spawn();
                });
                let _ = player.send_client_message(
                    Colour::from_rgba(0x55FF55FF),
                    &format!("Spawned {name} (id={npc_id})."),
                );
            }
        }
        "/npcstats" => {
            trigger.handled.set(true);
            let total = npcs.iter().count();
            let waiting = paused.iter().count();
            let stats = tick_stats();
            let _ = player.send_client_message(
                Colour::from_rgba(0x88CCFFFF),
                &format!(
                    "NPCs: {total} active, {waiting} paused | tick last={}us max={}us",
                    stats.last_tick_us, stats.max_tick_us
                ),
            );
        }
        "/clearnpcs" => {
            trigger.handled.set(true);
            let to_remove: Vec<NPC> = npcs.iter().map(|h| h.npc).collect();
            for (_, entity) in index.by_id.drain() {
                commands.entity(entity).despawn();
            }
            defer(move || {
                for npc in to_remove {
                    npc.destroy();
                }
            });
            let _ = player.send_client_message(
                Colour::from_rgba(0xFF7777FF),
                "Cleared all patrol NPCs.",
            );
        }
        _ => {}
    }
}

#[omprs_ecs::main(name = "ECS NPC Patrol", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);
    set_slow_tick_warn_ms(10);

    let mut app = App::new();
    app.add_plugins(NpcPatrolPlugin);
    register_app(app);

    log::info!("ECS NPC Patrol loaded. Commands: /spawnnpc, /npcstats, /clearnpcs");
}
