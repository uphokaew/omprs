//! Simple TDM converted from open.mp `gamemodes/simpletdm.pwn` to `omprs` + Bevy ECS.

use bevy_app::{App, Update};
use omprs::prelude::*;
use std::time::Instant;

const DIALOG_HELP: i32 = 0;
const DIALOG_SHOP: i32 = 1;

const NO_TEAM: i32 = 255;
const BLUE_TEAM: i32 = 0;
const RED_TEAM: i32 = 1;

const BLUE_COLOUR: u32 = 0x0000_BBAA;
const RED_COLOUR: u32 = 0xAA33_33AA;
const WHITE: u32 = 0xFFFF_FFFF;

const MAP_DURATION_SECS: u32 = 300;

struct MapConfig {
    interior: i32,
    blue_spawn: Vector3,
    red_spawn: Vector3,
}

const MAPS: [MapConfig; 3] = [
    // Jefferson
    MapConfig {
        interior: 15,
        blue_spawn: Vector3 {
            x: 2192.8801,
            y: -1141.5604,
            z: 1031.9156,
        },
        red_spawn: Vector3 {
            x: 2222.1797,
            y: -1149.0387,
            z: 1028.5592,
        },
    },
    // LVPD
    MapConfig {
        interior: 3,
        blue_spawn: Vector3 {
            x: 194.1510,
            y: 158.1058,
            z: 1004.4304,
        },
        red_spawn: Vector3 {
            x: 284.6884,
            y: 172.7467,
            z: 1009.0396,
        },
    },
    // Stadium
    MapConfig {
        interior: 14,
        blue_spawn: Vector3 {
            x: -1350.6875,
            y: 1591.8798,
            z: 1053.7849,
        },
        red_spawn: Vector3 {
            x: -1494.3888,
            y: 1564.8684,
            z: 1054.8218,
        },
    },
];

#[derive(Resource)]
struct TdmState {
    current_map: usize,
    remaining_secs: u32,
    last_tick: Instant,
    timer_td: Option<TextDraw>,
    rng_seed: u64,
}

impl TdmState {
    fn next_team(&mut self) -> i32 {
        // Simple LCG for zero-dependency random team selection (0 or 1)
        self.rng_seed = self.rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.rng_seed >> 33) & 1) as i32
    }
}

#[omprs::main(name = "Simple TDM", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);
    log::info!("Simple TDM loaded.");

    let _ = set_game_mode_text("Simple TDM");
    let _ = enable_stunt_bonus_for_all(false);
    let _ = use_ped_anims();
    let _ = set_weather(0);
    let _ = set_world_time(12);

    let _ = Class::add(
        0,
        287,
        Vector3 {
            x: 2296.5663,
            y: 2451.6270,
            z: 10.8203,
        },
        87.8270,
        Default::default(),
    );

    let timer_td = TextDraw::create(Vector2 { x: 558.9968, y: 28.0002 }, "300");
    if let Some(ref td) = timer_td {
        let _ = td.set_letter_size(Vector2 { x: 0.4, y: 1.6 });
        let _ = td.set_alignment(TextDrawAlignmentTypes::Left);
        let _ = td.set_color(Colour::from_rgba(WHITE));
        let _ = td.set_shadow(0);
        let _ = td.set_outline(1);
        let _ = td.set_background_color(Colour::from_rgba(0x0000_00FF));
        let _ = td.set_style(TextDrawStyle::FontBankGothic);
    }

    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(200));
    app.insert_resource(TdmState {
        current_map: 0,
        remaining_secs: MAP_DURATION_SECS,
        last_tick: Instant::now(),
        timer_td,
        rng_seed: omprs::gen_uid(),
    });
    app.add_systems(Update, map_timer_system);
    app.add_observer(on_player_connect);
    app.add_observer(on_player_request_class);
    app.add_observer(on_player_spawn);
    app.add_observer(on_player_death);
    app.add_observer(on_player_command);
    app.add_observer(on_dialog_response);
    register_app(app);
}

fn map_timer_system(mut state: ResMut<TdmState>) {
    if state.last_tick.elapsed().as_secs() < 1 {
        return;
    }
    state.last_tick = Instant::now();

    if state.remaining_secs > 0 {
        state.remaining_secs -= 1;
        if let Some(ref td) = state.timer_td {
            let _ = td.set_string(&state.remaining_secs.to_string());
        }
        return;
    }

    state.current_map = (state.current_map + 1) % MAPS.len();
    state.remaining_secs = MAP_DURATION_SECS;

    let max = max_players();
    for id in 0..max {
        if let Some(player) = Player::from_id(id) {
            let _ = player.set_team(state.next_team());
            let _ = player.spawn();
        }
    }
    let _ = send_client_message_to_all(Colour::from_rgba(WHITE).rgba(), "Starting a new map...");
}

fn on_player_connect(trigger: On<PlayerConnectEvent>, state: Res<TdmState>) {
    let player = trigger.player;
    let _ = player.set_team(NO_TEAM);
    let _ = player.send_client_message(Colour::from_rgba(WHITE), "Welcome to Simple TDM.");
    if let Some(ref td) = state.timer_td {
        let _ = td.show_for_player(&player);
    }
}

fn on_player_request_class(trigger: On<PlayerRequestClassEvent>) {
    let player = trigger.player;
    player.set_pos(Vector3 {
        x: 2296.5662,
        y: 2451.6270,
        z: 10.8202,
    });
    let _ = player.set_facing_angle(87.8271);
    let _ = player.set_camera_pos(Vector3 {
        x: 2293.3640,
        y: 2451.7341,
        z: 12.8202,
    });
    let _ = player.set_camera_look_at(
        Vector3 {
            x: 2296.5662,
            y: 2451.6270,
            z: 10.8203,
        },
        PlayerCameraCutType::Cut,
    );
}

fn on_player_spawn(trigger: On<PlayerSpawnEvent>, mut state: ResMut<TdmState>) {
    let player = trigger.player;
    if player.get_team() == NO_TEAM {
        let _ = player.set_team(state.next_team());
    }

    let _ = player.give_weapon(WeaponSlotData {
        id: PlayerWeapon::Colt45,
        ammo: 300,
    });
    let _ = player.give_weapon(WeaponSlotData {
        id: PlayerWeapon::Shotgun,
        ammo: 250,
    });

    let map = &MAPS[state.current_map];
    player.set_interior(map.interior);

    match player.get_team() {
        BLUE_TEAM => {
            let _ = player.set_skin(285);
            let _ = player.set_color(Colour::from_rgba(BLUE_COLOUR));
            player.set_pos(map.blue_spawn);
        }
        RED_TEAM => {
            let _ = player.set_skin(287);
            let _ = player.set_color(Colour::from_rgba(RED_COLOUR));
            player.set_pos(map.red_spawn);
        }
        _ => {}
    }
}

fn on_player_death(trigger: On<PlayerDeathEvent>) {
    let player = trigger.player;
    if let Some(killer) = trigger.killer {
        let _ = send_death_message(&killer, &player, trigger.reason as i32);
        let _ = killer.give_money(3500);
        let _ = killer.send_client_message(
            Colour::from_rgba(WHITE),
            "You killed someone, you got $3500.",
        );
    }
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    let player = trigger.player;
    match trigger.message.as_str() {
        "/help" => {
            let _ = player.show_dialog(
                DIALOG_HELP,
                DialogStyle::MsgBox,
                "Commands",
                "/help - this very same dialog.\n/kill - suicide.\n/shop - weapon shop.",
                "Close",
                "",
            );
            trigger.handled.set(true);
        }
        "/kill" => {
            let _ = player.send_client_message(Colour::from_rgba(WHITE), "You killed yourself.");
            player.set_health(0.0);
            trigger.handled.set(true);
        }
        "/shop" => {
            let _ = player.show_dialog(
                DIALOG_SHOP,
                DialogStyle::List,
                "Weapon Shop",
                "Desert Eagle - $3000\nAK-47 - $4500\nM4 - $5000\nSniper Rifle - $6000",
                "Buy",
                "Cancel",
            );
            trigger.handled.set(true);
        }
        _ => {}
    }
}

fn on_dialog_response(trigger: On<DialogResponseEvent>) {
    if trigger.dialog_id != DIALOG_SHOP || trigger.response != DialogResponse::Left {
        return;
    }

    let player = trigger.player;
    let item = match trigger.list_item {
        0 => Some((PlayerWeapon::Deagle, 300, 3000)),
        1 => Some((PlayerWeapon::AK47, 300, 4500)),
        2 => Some((PlayerWeapon::M4, 300, 5000)),
        3 => Some((PlayerWeapon::Rifle, 90, 6000)),
        _ => None,
    };

    if let Some((weapon, ammo, price)) = item {
        if player.get_money() < price {
            let _ = player.send_client_message(
                Colour::from_rgba(WHITE),
                &format!("You don't have enough money to buy this weapon (${price})."),
            );
        } else {
            let _ = player.give_weapon(WeaponSlotData { id: weapon, ammo });
            let _ = player.give_money(-price);
        }
    }
}
