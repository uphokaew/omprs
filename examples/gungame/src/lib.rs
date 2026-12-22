//! Gun Game converted from open.mp `gamemodes/gungame.pwn` to `omprs` + Bevy ECS.

use bevy_app::{App, Update};
use omprs::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

const KILLS_PER_LEVEL: u32 = 3;
const COLOUR_RED: u32 = 0xFF00_00FF;
const COLOUR_WHITE: u32 = 0xFFFF_FFFF;
const COLOUR_GREEN: u32 = 0x0080_00FF;

const SPAWN_POSITIONS: [(Vector3, f32); 9] = [
    (Vector3 { x: -1291.6622, y: 2513.7566, z: 87.0500 }, 355.3697),
    (Vector3 { x: -1303.8662, y: 2527.4270, z: 87.5878 }, 358.6714),
    (Vector3 { x: -1308.1099, y: 2544.3853, z: 87.7422 }, 171.4412),
    (Vector3 { x: -1321.0725, y: 2526.1138, z: 87.4379 }, 183.3481),
    (Vector3 { x: -1335.7893, y: 2520.8984, z: 87.0469 }, 270.7455),
    (Vector3 { x: -1298.5408, y: 2547.2991, z: 87.6747 }, 356.4313),
    (Vector3 { x: -1291.3345, y: 2533.8853, z: 87.7422 }, 92.7705),
    (Vector3 { x: -1288.5410, y: 2528.5769, z: 87.6331 }, 183.0114),
    (Vector3 { x: -1316.3402, y: 2499.9949, z: 87.0420 }, 271.8305),
];

const WEAPON_LIST: [PlayerWeapon; 14] = [
    PlayerWeapon::Colt45,
    PlayerWeapon::Silenced,
    PlayerWeapon::TEC9,
    PlayerWeapon::UZI,
    PlayerWeapon::MP5,
    PlayerWeapon::Grenade,
    PlayerWeapon::Shotgun,
    PlayerWeapon::Shotgspa,
    PlayerWeapon::Sawedoff,
    PlayerWeapon::Rifle,
    PlayerWeapon::AK47,
    PlayerWeapon::M4,
    PlayerWeapon::Sniper,
    PlayerWeapon::Deagle,
];

const CAM_POS: Vector3 = Vector3 { x: -1251.1089, y: 2551.7546, z: 104.6863 };
const CAM_LOOK: Vector3 = Vector3 { x: -1302.1554, y: 2533.4226, z: 93.8427 };

#[derive(Default)]
struct PlayerStatus {
    level: usize,
    kills_at_level: u32,
    dead: bool,
    holding_primary: bool,
}

#[derive(Resource)]
struct GunGameState {
    players: HashMap<i32, PlayerStatus>,
    respawn_td: Option<TextDraw>,
    game_in_progress: bool,
    restart_at: Option<Instant>,
    rng_seed: u64,
}

impl GunGameState {
    fn next_spawn(&mut self) -> (Vector3, f32) {
        self.rng_seed = self.rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        SPAWN_POSITIONS[((self.rng_seed >> 33) as usize) % SPAWN_POSITIONS.len()]
    }
}

#[omprs::main(name = "Gun Game", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);
    log::info!("Gun Game loaded.");

    let _ = set_game_mode_text("Gun Game");
    let _ = show_player_markers(0);

    let _ = Class::add(
        0,
        0,
        SPAWN_POSITIONS[0].0,
        SPAWN_POSITIONS[0].1,
        Default::default(),
    );

    let respawn_td = TextDraw::create(
        Vector2 { x: 320.0, y: 155.0 },
        "~y~Press '~r~~k~~VEHICLE_ENTER_EXIT~~y~' to spawn!",
    );
    if let Some(ref td) = respawn_td {
        let _ = td.set_alignment(TextDrawAlignmentTypes::Center);
        let _ = td.set_background_color(Colour::from_rgba(0x0000_00FF));
        let _ = td.set_style(TextDrawStyle::FontBankGothic);
        let _ = td.set_letter_size(Vector2 { x: 0.55, y: 1.5 });
        let _ = td.set_color(Colour::from_rgba(0xFFFF_00FF));
        let _ = td.set_outline(0);
        let _ = td.set_shadow(3);
    }

    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(250));
    app.insert_resource(GunGameState {
        players: HashMap::new(),
        respawn_td,
        game_in_progress: true,
        restart_at: None,
        rng_seed: omprs::gen_uid(),
    });
    app.add_systems(Update, round_restart_system);
    app.add_observer(on_player_request_class);
    app.add_observer(on_player_connect);
    app.add_observer(on_player_disconnect);
    app.add_observer(on_player_spawn);
    app.add_observer(on_player_death);
    app.add_observer(on_player_take_damage);
    app.add_observer(on_player_update);
    register_app(app);
}

fn round_restart_system(state: Res<GunGameState>) {
    if let Some(at) = state.restart_at {
        if Instant::now() >= at {
            let _ = send_rcon_command("gmx");
        }
    }
}

fn on_player_request_class(trigger: On<PlayerRequestClassEvent>) {
    let p = trigger.player;
    p.set_pos(Vector3 { x: 1958.3783, y: 1343.1572, z: 15.3746 });
    let _ = p.set_camera_pos(CAM_POS);
    let _ = p.set_camera_look_at(CAM_LOOK, PlayerCameraCutType::Cut);
}

fn on_player_connect(trigger: On<PlayerConnectEvent>, mut state: ResMut<GunGameState>) {
    let p = trigger.player;
    let _ = p.send_client_message(Colour::from_rgba(COLOUR_RED), "Welcome to Gun Game! The rules are simple:");
    let _ = p.send_client_message(Colour::from_rgba(COLOUR_WHITE), "Advance weapons by killing other players.");
    let _ = p.send_client_message(Colour::from_rgba(COLOUR_WHITE), "The final tier is the Desert Eagle — get 3 kills to win!");
    let _ = p.send_client_message(Colour::from_rgba(COLOUR_WHITE), "Knife kills demote the victim by one tier.");
    let _ = p.set_color(Colour::from_rgba(COLOUR_RED));
    if let Some(ref td) = state.respawn_td {
        let _ = td.hide_for_player(&p);
    }
    state.players.insert(
        p.get_id(),
        PlayerStatus {
            level: 0,
            kills_at_level: 0,
            dead: true,
            holding_primary: true,
        },
    );
}

fn on_player_disconnect(trigger: On<PlayerDisconnectEvent>, mut state: ResMut<GunGameState>) {
    state.players.remove(&trigger.player.get_id());
}

fn on_player_spawn(trigger: On<PlayerSpawnEvent>, mut state: ResMut<GunGameState>) {
    let p = trigger.player;
    let (pos, angle) = state.next_spawn();
    p.set_pos(pos);
    let _ = p.set_facing_angle(angle);
    let _ = p.set_world_bounds(Vector4 {
        x: -1274.2817,
        y: -1358.5095,
        z: 2575.6509,
        w: 2472.3486,
    });
    let _ = p.set_camera_behind_player();

    let status = state.players.entry(p.get_id()).or_default();
    status.dead = false;
    status.holding_primary = true;
    let weapon = WEAPON_LIST[status.level.min(WEAPON_LIST.len() - 1)];

    let _ = p.give_weapon(WeaponSlotData { id: PlayerWeapon::Knife, ammo: 1 });
    let _ = p.give_weapon(WeaponSlotData { id: weapon, ammo: 65535 });
}

fn on_player_death(trigger: On<PlayerDeathEvent>, mut state: ResMut<GunGameState>) {
    let victim = trigger.player;
    let vid = victim.get_id();
    victim.toggle_spectating(true);
    if let Some(ref td) = state.respawn_td {
        let _ = td.show_for_player(&victim);
    }
    state.players.entry(vid).or_default().dead = true;

    let Some(killer) = trigger.killer else {
        let _ = victim.set_camera_pos(CAM_POS);
        let _ = victim.set_camera_look_at(CAM_LOOK, PlayerCameraCutType::Cut);
        return;
    };

    let _ = send_death_message(&killer, &victim, trigger.reason as i32);
    victim.spectate_player(&killer, PlayerSpectateMode::Normal);

    // Knife kill demotes the victim
    if trigger.reason == PlayerWeapon::Knife as i32 {
        let _ = killer.show_game_text("~r~Humiliation!~n~~y~You demoted someone!", 1650, 6);
        let _ = victim.show_game_text("~r~Humiliated~n~~y~You got demoted!", 1650, 6);
        let vs = state.players.entry(vid).or_default();
        vs.level = vs.level.saturating_sub(1);
        vs.kills_at_level = 0;
    }

    let kid = killer.get_id();
    let ks = state.players.entry(kid).or_default();
    ks.kills_at_level += 1;

    if ks.kills_at_level >= KILLS_PER_LEVEL {
        ks.kills_at_level = 0;
        ks.level += 1;

        if ks.level >= WEAPON_LIST.len() {
            state.game_in_progress = false;
            state.restart_at = Some(Instant::now() + std::time::Duration::from_secs(8));
            let _ = send_client_message_to_all(COLOUR_GREEN, "The game has ended! Restarting in 8 seconds...");
            let max = max_players();
            for id in 0..max {
                if let Some(p) = Player::from_id(id) {
                    p.toggle_spectating(true);
                    let _ = p.set_camera_pos(CAM_POS);
                    let _ = p.set_camera_look_at(CAM_LOOK, PlayerCameraCutType::Cut);
                }
            }
        } else {
            let new_weapon = WEAPON_LIST[ks.level];
            let _ = killer.show_game_text("~r~Player Killed!~n~~y~Advanced to the next tier!", 1650, 6);
            let _ = killer.set_score((ks.level + 1) as i32);
            let _ = killer.reset_weapons();
            let _ = killer.give_weapon(WeaponSlotData { id: PlayerWeapon::Knife, ammo: 1 });
            let _ = killer.give_weapon(WeaponSlotData { id: new_weapon, ammo: 65535 });
        }
    } else {
        let left = KILLS_PER_LEVEL - ks.kills_at_level;
        let _ = killer.show_game_text(&format!("~r~{left}~y~ kills till level up!"), 1000, 4);
    }
}

fn on_player_take_damage(trigger: On<PlayerTakeDamageEvent>) {
    let p = trigger.player;
    let multiplier = if trigger.part == BodyPart::Head { 3.0 } else { 2.0 };
    p.set_health(p.get_health() - trigger.amount * multiplier);
}

fn on_player_update(trigger: On<PlayerUpdateEvent>, mut state: ResMut<GunGameState>) {
    let p = trigger.player;
    let pid = p.get_id();
    let in_progress = state.game_in_progress;
    let s = &mut *state;
    let Some(status) = s.players.get_mut(&pid) else {
        return;
    };

    if !status.dead {
        let current = p.get_weapon();
        if current == PlayerWeapon::Fist {
            if status.holding_primary {
                let _ = p.set_armed_weapon(PlayerWeapon::Knife);
                status.holding_primary = false;
            } else {
                let _ = p.set_armed_weapon(WEAPON_LIST[status.level.min(WEAPON_LIST.len() - 1)]);
                status.holding_primary = true;
            }
        } else {
            status.holding_primary = current != PlayerWeapon::Knife;
        }
    } else if in_progress {
        let keys = p.get_keys();
        if keys.keys & 16 != 0 {
            // KEY_SECONDARY_ATTACK (F / Enter)
            p.toggle_spectating(false);
            let _ = p.spawn();
            if let Some(ref td) = s.respawn_td {
                let _ = td.hide_for_player(&p);
            }
            status.dead = false;
        }
    }
}
