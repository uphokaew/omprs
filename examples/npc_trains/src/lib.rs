//! Continuous-loop Train NPCs converted from open.mp `filterscripts/npc_trains.pwn`.
//!
//! Requires the 5 recording files inside `npcmodes/recordings/`:
//! - `TRAIN_UNITY_TO_MARKET.rec`
//! - `TRAIN_MARKET_TO_CRANBERRY.rec`
//! - `TRAIN_CRANBERRY_TO_YELLOW_BELL.rec`
//! - `TRAIN_YELLOW_BELL_TO_LINDEN.rec`
//! - `TRAIN_LINDEN_TO_UNITY.rec`

use bevy_app::App;
use omprs::prelude::*;
use std::collections::HashMap;

const STREAK_TRAIN_MODEL: i32 = 538;
const TRAIN_NPC_SKIN: i32 = 7;

const TRAIN_NAMES: [&str; 5] = [
    "TrainDriverUnity",
    "TrainDriverMarket",
    "TrainDriverCranberry",
    "TrainDriverYellowBell",
    "TrainDriverLinden",
];

const ROUTE_RECORDINGS: [&str; 5] = [
    "TRAIN_UNITY_TO_MARKET",
    "TRAIN_MARKET_TO_CRANBERRY",
    "TRAIN_CRANBERRY_TO_YELLOW_BELL",
    "TRAIN_YELLOW_BELL_TO_LINDEN",
    "TRAIN_LINDEN_TO_UNITY",
];

// Initial station coordinates matching the 5 Streak trains
const TRAIN_SPAWNS: [Vector3; 5] = [
    Vector3 { x: 1700.7551, y: -1953.6531, z: 14.8756 },   // Unity Station
    Vector3 { x: 830.0000, y: -1360.0000, z: -1.5000 },    // Market Station
    Vector3 { x: -1944.0000, y: 130.0000, z: 27.0000 },    // Cranberry Station
    Vector3 { x: 1462.0000, y: 2632.0000, z: 11.8000 },    // Yellow Bell Station
    Vector3 { x: 2864.0000, y: 1290.0000, z: 11.8000 },    // Linden Station
];

struct TrainSlot {
    vehicle: Vehicle,
    cycle: usize,
}

#[derive(Resource, Default)]
struct TrainSystem {
    trains: HashMap<i32, TrainSlot>,
}

#[omprs::main(name = "NPC Trains", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs::init_omp_logger(log::Level::Info);
    log::info!("NPC Trains filterscript loaded.");

    let mut system = TrainSystem::default();
    let mut created_npcs: Vec<(i32, NPC)> = Vec::new();

    // 1) สร้างรถไฟ + NPC (ยังไม่เรียก spawn!)
    for i in 0..TRAIN_NAMES.len() {
        let Some(vehicle) = Vehicle::create_static(
            STREAK_TRAIN_MODEL,
            TRAIN_SPAWNS[i],
            0.0,
            -1,
            -1,
            -1,
            false,
        ) else {
            log::warn!("Failed to create train vehicle for {}", TRAIN_NAMES[i]);
            continue;
        };

        let mut npc_id = -1;
        if let Some(npc) = NPC::create(TRAIN_NAMES[i], &mut npc_id) {
            let _ = npc.set_skin(TRAIN_NPC_SKIN);
            system.trains.insert(npc_id, TrainSlot { vehicle, cycle: i });
            created_npcs.push((npc_id, npc));
            log::info!("Created train NPC '{}' (id={npc_id})", TRAIN_NAMES[i]);
        } else {
            log::warn!("Failed to create train NPC '{}'", TRAIN_NAMES[i]);
        }
    }

    // 2) ลงทะเบียน Bevy App & Observers *ก่อน* สั่ง spawn
    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(500));
    app.insert_resource(system);
    app.add_observer(on_npc_spawn);
    app.add_observer(on_npc_playback_end);
    app.add_observer(on_player_command);
    register_app(app);

    // 3) สั่ง spawn — ตอนนี้ on_npc_spawn จะทำงานทันที!
    for (_id, npc) in created_npcs {
        let _ = npc.spawn();
    }
}

fn on_npc_spawn(trigger: On<NpcSpawnEvent>, state: Res<TrainSystem>) {
    let npc = trigger.npc;
    let id = npc.get_id();
    let Some(slot) = state.trains.get(&id) else {
        return;
    };

    let _ = npc.put_in_vehicle(&slot.vehicle, 0);
    let rec = ROUTE_RECORDINGS[slot.cycle];
    let _ = npc.start_playback(rec, false, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    log::info!("Train NPC id={id} started route '{rec}'");
}

fn on_npc_playback_end(trigger: On<NpcPlaybackEndEvent>, mut state: ResMut<TrainSystem>) {
    let npc = trigger.npc;
    let id = npc.get_id();
    let Some(slot) = state.trains.get_mut(&id) else {
        return;
    };

    slot.cycle = (slot.cycle + 1) % ROUTE_RECORDINGS.len();
    let rec = ROUTE_RECORDINGS[slot.cycle];
    let _ = npc.start_playback(rec, false, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    log::debug!("Train NPC id={id} switched to route '{rec}'");
}

const STATION_LABELS: [&str; 5] = [
    "Unity Station (LS)",
    "Market Station (LS)",
    "Cranberry Station (SF)",
    "Yellow Bell Station (LV)",
    "Linden Station (LV)",
];

fn on_player_command(trigger: On<PlayerCommandTextEvent>, state: Res<TrainSystem>) {
    let player = trigger.player;
    let msg = trigger.message.trim();

    if msg == "/trains" {
        let _ = player.send_client_message(
            Colour::from_rgba(0xFFFF_00FF),
            "Usage: /train [0-4]  (teleports right next to the live train)",
        );
        for (i, label) in STATION_LABELS.iter().enumerate() {
            let _ = player.send_client_message(
                Colour::from_rgba(0xFFFF_FFFF),
                &format!("  {i} - {label}"),
            );
        }
        trigger.handled.set(true);
        return;
    }

    if let Some(arg) = msg.strip_prefix("/train") {
        let target_idx: usize = match arg.trim() {
            "" => 0,
            raw => match raw.parse::<usize>() {
                Ok(n) if n < TRAIN_SPAWNS.len() => n,
                _ => {
                    let _ = player.send_client_message(
                        Colour::from_rgba(0xFF44_44FF),
                        "Invalid train index. Use /train [0-4] or /trains.",
                    );
                    trigger.handled.set(true);
                    return;
                }
            },
        };

        // ดึงพิกัดสดของรถไฟขบวนที่เลือก (ถ้ายังไม่พร้อมจะ fallback ไปสถานี)
        let pos = state
            .trains
            .values()
            .nth(target_idx)
            .map(|slot| slot.vehicle.get_pos())
            .unwrap_or(TRAIN_SPAWNS[target_idx]);

        player.set_pos(Vector3 {
            x: pos.x + 5.0,
            y: pos.y + 5.0,
            z: pos.z + 2.0,
        });
        let _ = player.send_client_message(
            Colour::from_rgba(0x33AA_33FF),
            &format!("Teleported to live train #{target_idx} ({:.1}, {:.1}, {:.1})", pos.x, pos.y, pos.z),
        );
        trigger.handled.set(true);
    }
}