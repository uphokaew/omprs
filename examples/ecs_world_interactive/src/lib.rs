//! Pure-ECS world entities example covering:
//! - `Object` moving elevator/gate reversing automatically via `On<ObjectMovedEvent>`.
//! - `GangZone` flashing when players enter/leave.
//! - `Pickup` healing trigger.
//! - `Actor` with overhead 3D `TextLabel`.
//! - `Vehicle` spawn command (`/car`) and `Checkpoint` commands (`/cp`, `/clearcp`).

use omprs_ecs::api::ObjectMoveData;
use omprs_ecs::prelude::*;
use omprs_ecs::runtime::defer;
use std::collections::HashMap;

#[derive(Component)]
struct Elevator {
    object: Object,
    low_pos: Vector3,
    high_pos: Vector3,
    going_up: bool,
}

#[derive(Component)]
struct HealPickup {
    #[allow(dead_code)]
    pickup: Pickup,
}

#[derive(Component)]
struct SafeZone {
    zone: GangZone,
}

#[derive(Component)]
struct GuardActor {
    #[allow(dead_code)]
    actor: Actor,
    #[allow(dead_code)]
    label_handle: usize,
}

#[derive(Resource, Default)]
struct WorldIndices {
    objects: HashMap<i32, Entity>,
    pickups: HashMap<i32, Entity>,
    zones: HashMap<i32, Entity>,
}

struct WorldInteractivePlugin;

impl Plugin for WorldInteractivePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BevyTickConfig::from_millis(50))
            .init_resource::<WorldIndices>()
            .add_systems(Startup, spawn_world_entities)
            .add_observer(on_player_connect)
            .add_observer(on_object_moved)
            .add_observer(on_pickup)
            .add_observer(on_enter_zone)
            .add_observer(on_leave_zone)
            .add_observer(on_enter_checkpoint)
            .add_observer(on_player_command);
    }
}

fn spawn_world_entities(mut commands: Commands, mut indices: ResMut<WorldIndices>) {
    // 1. Auto-reversing elevator object
    let low_pos = Vector3::new(1482.0, -1720.0, 13.5);
    let high_pos = Vector3::new(1482.0, -1720.0, 22.0);
    if let Some(obj) = Object::create(3095, low_pos, Vector3::default(), 200.0) {
        let obj_id = obj.get_id();
        let _ = obj.move_object(ObjectMoveData { target_pos: high_pos, target_rot: Vector3::default(), speed: 2.0 });
        let entity = commands
            .spawn(Elevator {
                object: obj,
                low_pos,
                high_pos,
                going_up: true,
            })
            .id();
        indices.objects.insert(obj_id, entity);
    }

    // 2. Healing pickup
    if let Some(pickup) = Pickup::create(1240, 2, Vector3::new(1480.0, -1700.0, 14.0), 0) {
        let pid = pickup.get_id();
        let entity = commands.spawn(HealPickup { pickup }).id();
        indices.pickups.insert(pid, entity);
    }

    // 3. Safe GangZone around Pershing Square
    let bounds = GangZonePos {
        min: Vector2::new(1450.0, -1740.0),
        max: Vector2::new(1520.0, -1660.0),
    };
    if let Some(zone) = GangZone::create(bounds) {
        let zid = zone.get_id();
        let _ = zone.use_check(true);
        let entity = commands.spawn(SafeZone { zone }).id();
        indices.zones.insert(zid, entity);
    }

    // 4. Static guard Actor + 3D TextLabel
    if let Some(actor) = Actor::create_actor(280, Vector3::new(1481.0, -1705.0, 14.0), 180.0) {
        let _ = actor.set_invulnerable(true);
        if let Some(label) = TextLabel::create(
            "City Guard\n[Safe Zone]",
            Colour::from_rgba(0x55FF55FF),
            Vector3::new(1481.0, -1705.0, 15.2),
            20.0,
            0,
            true,
        ) {
            commands.spawn(GuardActor { actor, label_handle: label.get_handle() as usize });
        }
    }
}

fn on_player_connect(trigger: On<PlayerConnectEvent>, zones: Query<&SafeZone>) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }
    for safe in &zones {
        let _ = safe.zone.show_for_player(&player, Colour::from_rgba(0x00FF0044));
    }
}

fn on_object_moved(
    trigger: On<ObjectMovedEvent>,
    indices: Res<WorldIndices>,
    mut elevators: Query<&mut Elevator>,
) {
    let id = trigger.object.get_id();
    let Some(&entity) = indices.objects.get(&id) else {
        return;
    };
    if let Ok(mut elev) = elevators.get_mut(entity) {
        elev.going_up = !elev.going_up;
        let next = if elev.going_up {
            elev.high_pos
        } else {
            elev.low_pos
        };
        let obj_ptr = elev.object.get_handle() as usize;
        defer(move || {
            let obj = Object::new(obj_ptr as *const std::ffi::c_void);
            let _ = obj.move_object(ObjectMoveData { target_pos: next, target_rot: Vector3::default(), speed: 2.0 });
        });
    }
}

fn on_pickup(
    trigger: On<PlayerPickUpPickupEvent>,
    indices: Res<WorldIndices>,
    heals: Query<(), With<HealPickup>>,
) {
    let player = trigger.player;
    let id = trigger.pickup.get_id();
    if let Some(&entity) = indices.pickups.get(&id)
        && heals.get(entity).is_ok()
    {
        let _ = player.set_health(100.0);
        let _ = player.send_client_message(Colour::from_rgba(0x55FF55FF), "Health restored!");
    }
}

fn on_enter_zone(
    trigger: On<PlayerEnterGangZoneEvent>,
    indices: Res<WorldIndices>,
    zones: Query<&SafeZone>,
) {
    let id = trigger.zone.get_id();
    if let Some(&entity) = indices.zones.get(&id)
        && let Ok(safe) = zones.get(entity)
    {
        let _ = safe
            .zone
            .flash_for_player(&trigger.player, Colour::from_rgba(0xFFFF0066));
        let _ = trigger
            .player
            .send_client_message(Colour::from_rgba(0x55FF55FF), "Entered safe zone.");
    }
}

fn on_leave_zone(
    trigger: On<PlayerLeaveGangZoneEvent>,
    indices: Res<WorldIndices>,
    zones: Query<&SafeZone>,
) {
    let id = trigger.zone.get_id();
    if let Some(&entity) = indices.zones.get(&id)
        && let Ok(safe) = zones.get(entity)
    {
        let _ = safe.zone.stop_flash_for_player(&trigger.player);
        let _ = trigger
            .player
            .send_client_message(Colour::from_rgba(0xFFAA44FF), "Left safe zone.");
    }
}

fn on_enter_checkpoint(trigger: On<PlayerEnterCheckpointEvent>) {
    let player = trigger.player;
    let _ = player.disable_player_checkpoint();
    let _ = player.send_client_message(Colour::from_rgba(0x88CCFFFF), "Checkpoint reached!");
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }

    match trigger.message.as_str() {
        "/car" => {
            trigger.handled.set(true);
            let pos = player.get_pos();
            let angle = player.get_facing_angle();
            if let Some(veh) = Vehicle::create(411, pos, angle, 3, 3, -1, false) {
                defer(move || {
                    let _ = player.put_in_vehicle(&veh, 0);
                });
                let _ = player.send_client_message(Colour::from_rgba(0x55FF55FF), "Spawned Infernus.");
            }
        }
        "/cp" => {
            trigger.handled.set(true);
            let _ = player.set_player_checkpoint(Vector3::new(1480.0, -1690.0, 14.0), 4.0);
            let _ = player.send_client_message(Colour::from_rgba(0x88CCFFFF), "Checkpoint set.");
        }
        "/clearcp" => {
            trigger.handled.set(true);
            let _ = player.disable_player_checkpoint();
        }
        _ => {}
    }
}

#[omprs_ecs::main(name = "ECS World Interactive", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins(WorldInteractivePlugin);
    register_app(app);

    log::info!("ECS World Interactive loaded. Commands: /car, /cp, /clearcp");
}
