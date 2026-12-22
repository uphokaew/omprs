//! Neverending Derby converted from open.mp `gamemodes/derby.pwn` to `omprs` + Bevy ECS.

use bevy_app::{App, Update};
use omprs::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

const COLOUR_WHITE: u32 = 0xFFFF_FFFF;
const DERBY_MIN_Z: f32 = 98.8186;
const DERBY_VEHICLE_CHANGE_SECS: u64 = 10 * 60;

struct DerbyVehicle {
    model_id: i32,
    name: &'static str,
}

const DERBY_VEHICLES: [DerbyVehicle; 11] = [
    DerbyVehicle { model_id: 423, name: "Mr. Whoopee" },
    DerbyVehicle { model_id: 424, name: "BF Injection" },
    DerbyVehicle { model_id: 431, name: "Bus" },
    DerbyVehicle { model_id: 470, name: "Patriot" },
    DerbyVehicle { model_id: 489, name: "Rancher" },
    DerbyVehicle { model_id: 494, name: "Hotring Racer" },
    DerbyVehicle { model_id: 495, name: "Sandking" },
    DerbyVehicle { model_id: 500, name: "Mesa" },
    DerbyVehicle { model_id: 504, name: "Bloodring Banger" },
    DerbyVehicle { model_id: 568, name: "Bandito" },
    DerbyVehicle { model_id: 573, name: "Dune" },
];

const SPAWN_POSITIONS: [(Vector3, f32); 5] = [
    (Vector3 { x: -286.0154, y: 2170.4055, z: 113.1998 }, 24.9575),
    (Vector3 { x: -282.2158, y: 2171.8750, z: 113.0660 }, 356.8835),
    (Vector3 { x: -277.9834, y: 2171.0759, z: 112.9337 }, 324.5068),
    (Vector3 { x: -275.2377, y: 2167.6433, z: 112.9016 }, 315.8257),
    (Vector3 { x: -282.1338, y: 2164.4744, z: 113.1198 }, 340.6168),
];

const SPECTATE_LOCATIONS: [(Vector3, Vector3); 4] = [
    (
        Vector3 { x: -491.6039, y: 2507.6335, z: 192.6075 },
        Vector3 { x: -490.9164, y: 2506.9109, z: 192.2130 },
    ),
    (
        Vector3 { x: 129.4124, y: 2392.3538, z: 208.0453 },
        Vector3 { x: 128.5621, y: 2391.8315, z: 207.6809 },
    ),
    (
        Vector3 { x: 59.2768, y: 2085.0254, z: 215.9476 },
        Vector3 { x: 58.7588, y: 2085.8782, z: 215.5232 },
    ),
    (
        Vector3 { x: -388.2449, y: 2133.5051, z: 179.3613 },
        Vector3 { x: -387.4951, y: 2134.1648, z: 178.9019 },
    ),
];

#[derive(Resource)]
struct DerbyState {
    spawn_vehicle_model: i32,
    spawn_cycle: usize,
    player_vehicles: HashMap<i32, Vehicle>,
    spectate_index: HashMap<i32, usize>,
    last_bounds_check: Instant,
    last_vehicle_change: Instant,
    rng_seed: u64,
}

impl DerbyState {
    fn next_rand(&mut self) -> usize {
        self.rng_seed = self.rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.rng_seed >> 33) as usize
    }

    fn destroy_player_vehicle(&mut self, player_id: i32) {
        if let Some(veh) = self.player_vehicles.remove(&player_id) {
            veh.destroy();
        }
    }
}

#[omprs::main(name = "Neverending Derby", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);
    log::info!("Neverending Derby loaded.");

    let _ = set_game_mode_text("Neverending Derby");
    let _ = enable_stunt_bonus_for_all(false);
    let _ = set_weather(18);
    let _ = set_world_time(20);

    let spawn_pos = Vector3 {
        x: -279.9328,
        y: 2166.9966,
        z: 106.6839,
    };
    for _ in 0..3 {
        let _ = Class::add(0, 0, spawn_pos, 269.1425, Default::default());
    }

    let ramps = [
        (Vector3 { x: -138.88177, y: 2289.22510, z: 113.03210 }, Vector3 { x: -0.9, y: -9.22, z: -20.04 }),
        (Vector3 { x: -213.29880, y: 2316.17163, z: 101.34100 }, Vector3 { x: -0.9, y: -7.62, z: -20.04 }),
        (Vector3 { x: -29.21287, y: 2251.18701, z: 121.08775 }, Vector3 { x: -0.9, y: -1.50, z: -17.64 }),
        (Vector3 { x: -351.50629, y: 2360.31567, z: 108.56236 }, Vector3 { x: 1.96, y: -4.48, z: -0.36 }),
        (Vector3 { x: -431.37790, y: 2360.92432, z: 105.44030 }, Vector3 { x: 1.96, y: 0.00, z: -0.36 }),
    ];
    for (pos, rot) in ramps {
        let _ = Object::create(18450, pos, rot, 0.0);
    }

    let now = Instant::now();
    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(250));
    app.insert_resource(DerbyState {
        spawn_vehicle_model: 495,
        spawn_cycle: 0,
        player_vehicles: HashMap::new(),
        spectate_index: HashMap::new(),
        last_bounds_check: now,
        last_vehicle_change: now,
        rng_seed: omprs::gen_uid(),
    });
    app.add_systems(Update, (bounds_check_system, vehicle_change_system));
    app.add_observer(on_player_request_class);
    app.add_observer(on_player_connect);
    app.add_observer(on_player_disconnect);
    app.add_observer(on_player_spawn);
    app.add_observer(on_player_death);
    app.add_observer(on_player_state_change);
    app.add_observer(on_player_command);
    register_app(app);
}

fn bounds_check_system(state: Res<DerbyState>) {
    if state.last_bounds_check.elapsed().as_secs() < 3 {
        return;
    }
    for (&player_id, veh) in &state.player_vehicles {
        if let Some(player) = Player::from_id(player_id) {
            let pos = player.get_pos();
            if pos.z <= DERBY_MIN_Z {
                let _ = veh.set_health(-1.0);
            }
        }
    }
}

fn vehicle_change_system(mut state: ResMut<DerbyState>) {
    if state.last_bounds_check.elapsed().as_secs() >= 3 {
        state.last_bounds_check = Instant::now();
    }
    if state.last_vehicle_change.elapsed().as_secs() < DERBY_VEHICLE_CHANGE_SECS {
        return;
    }
    state.last_vehicle_change = Instant::now();

    let mut chosen = &DERBY_VEHICLES[0];
    for _ in 0..8 {
        let candidate = &DERBY_VEHICLES[state.next_rand() % DERBY_VEHICLES.len()];
        if candidate.model_id != state.spawn_vehicle_model {
            chosen = candidate;
            break;
        }
    }
    state.spawn_vehicle_model = chosen.model_id;
    let _ = game_text_for_all(&format!("vehicle change!~n~{}", chosen.name), 5000, 6);
}

fn on_player_request_class(trigger: On<PlayerRequestClassEvent>, mut state: ResMut<DerbyState>) {
    let pid = trigger.player.get_id();
    let idx = state.spectate_index.entry(pid).or_insert(0);
    *idx = (*idx + 1) % SPECTATE_LOCATIONS.len();
    let (cam_pos, look_at) = SPECTATE_LOCATIONS[*idx];

    let _ = trigger.player.set_camera_pos(cam_pos);
    let _ = trigger.player.set_camera_look_at(look_at, PlayerCameraCutType::Cut);
}

fn on_player_connect(trigger: On<PlayerConnectEvent>) {
    let name = trigger.player.get_name();
    let _ = send_client_message_to_all(
        COLOUR_WHITE,
        &format!("{{AAAAAA}}{name} {{FFFFFF}}has joined the neverending derby!"),
    );
}

fn on_player_disconnect(trigger: On<PlayerDisconnectEvent>, mut state: ResMut<DerbyState>) {
    let pid = trigger.player.get_id();
    state.spectate_index.remove(&pid);
    state.destroy_player_vehicle(pid);
}

fn on_player_spawn(trigger: On<PlayerSpawnEvent>, mut state: ResMut<DerbyState>) {
    let player = trigger.player;
    let pid = player.get_id();
    state.destroy_player_vehicle(pid);

    let (pos, angle) = SPAWN_POSITIONS[state.spawn_cycle];
    state.spawn_cycle = (state.spawn_cycle + 1) % SPAWN_POSITIONS.len();

    let c1 = (state.next_rand() % 128) as i32;
    let c2 = (state.next_rand() % 128) as i32;
    if let Some(veh) = Vehicle::create_static(state.spawn_vehicle_model, pos, angle, c1, c2, -1, true) {
        player.put_in_vehicle(&veh, 0);
        state.player_vehicles.insert(pid, veh);
    }
}

fn on_player_death(trigger: On<PlayerDeathEvent>, mut state: ResMut<DerbyState>) {
    state.destroy_player_vehicle(trigger.player.get_id());
}

fn on_player_state_change(trigger: On<PlayerStateChangeEvent>, state: Res<DerbyState>) {
    if trigger.old_state == PlayerState::Driver && trigger.new_state == PlayerState::OnFoot {
        if let Some(veh) = state.player_vehicles.get(&trigger.player.get_id()) {
            trigger.player.put_in_vehicle(veh, 0);
        }
    }
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/kill" {
        trigger.player.set_health(-1.0);
        trigger.handled.set(true);
    }
}
