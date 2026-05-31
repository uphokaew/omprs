//! ระบบการเชื่อมต่อและส่งผ่านเหตุการณ์ Bevy (Bevy Event Bridge & Dispatcher)
//!
//! ทำหน้าที่แปลงเหตุการณ์ระดับล่าง (FFI Callbacks) จากเซิร์ฟเวอร์ open.mp
//! ไปเป็นเหตุการณ์ของ Bevy ECS Event ที่ปลอดภัย ปราศจากพอยน์เตอร์ที่ไม่ปลอดภัย (Raw Pointers)
//! และทำงานร่วมกับ Observers ของ Bevy ได้อย่างเป็นระบบ

use crate::events::Events;
use crate::types::network::PeerDisconnectReason;
use crate::types::vector::Vector3;
use crate::players::{Player, PlayerWeapon, PlayerState, BodyPart, PlayerClickSource};
use crate::actors::Actor;
use crate::vehicles::{Vehicle, UnoccupiedVehicleUpdate};
use crate::objects::{Object, PlayerObject, ObjectAttachmentSlotData, ObjectEditResponse};
use crate::gangzones::GangZone;
use crate::pickups::Pickup;
use crate::textdraws::{TextDraw, PlayerTextDraw};
use crate::dialogs::DialogResponse;
use crate::models::ModelDownloadType;
use bevy_ecs::event::Event;
use std::cell::Cell;
use std::rc::Rc;

// 1
#[derive(Event)]
pub struct PlayerRequestSpawnEvent {
    pub player: Player,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerRequestSpawnEvent {}
unsafe impl Sync for PlayerRequestSpawnEvent {}

// 2
#[derive(Event, Debug, Clone)]
pub struct PlayerSpawnEvent {
    pub player: Player,
}

unsafe impl Send for PlayerSpawnEvent {}
unsafe impl Sync for PlayerSpawnEvent {}

// 3
#[derive(Event)]
pub struct IncomingConnectionEvent {
    pub player: Player,
    pub ip_address: String,
    pub port: i32,
}

unsafe impl Send for IncomingConnectionEvent {}
unsafe impl Sync for IncomingConnectionEvent {}

// 4
#[derive(Event, Debug, Clone)]
pub struct PlayerConnectEvent {
    pub player: Player,
}

unsafe impl Send for PlayerConnectEvent {}
unsafe impl Sync for PlayerConnectEvent {}

// 5
#[derive(Event, Debug, Clone)]
pub struct PlayerDisconnectEvent {
    pub player: Player,
    pub reason: PeerDisconnectReason,
}

unsafe impl Send for PlayerDisconnectEvent {}
unsafe impl Sync for PlayerDisconnectEvent {}

// 6
#[derive(Event)]
pub struct PlayerStreamInEvent {
    pub player: Player,
    pub for_player: Player,
}

unsafe impl Send for PlayerStreamInEvent {}
unsafe impl Sync for PlayerStreamInEvent {}

// 7
#[derive(Event)]
pub struct PlayerStreamOutEvent {
    pub player: Player,
    pub for_player: Player,
}

unsafe impl Send for PlayerStreamOutEvent {}
unsafe impl Sync for PlayerStreamOutEvent {}

// 8
#[derive(Event, Clone)]
pub struct PlayerTextEvent {
    pub player: Player,
    pub message: String,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerTextEvent {}
unsafe impl Sync for PlayerTextEvent {}

// 9
#[derive(Event, Clone)]
pub struct PlayerCommandTextEvent {
    pub player: Player,
    pub message: String,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerCommandTextEvent {}
unsafe impl Sync for PlayerCommandTextEvent {}

// 10
#[derive(Event)]
pub struct ReceivePacketEvent {
    pub player: Player,
    pub id: i32,
    pub data_ptr: *mut u8,
    pub data_len: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for ReceivePacketEvent {}
unsafe impl Sync for ReceivePacketEvent {}

// 11
#[derive(Event)]
pub struct ReceiveRpcEvent {
    pub player: Player,
    pub id: i32,
    pub data_ptr: *mut u8,
    pub data_len: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for ReceiveRpcEvent {}
unsafe impl Sync for ReceiveRpcEvent {}

// 12
#[derive(Event)]
pub struct PlayerShotMissedEvent {
    pub player: Player,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerShotMissedEvent {}
unsafe impl Sync for PlayerShotMissedEvent {}

// 13
#[derive(Event)]
pub struct PlayerShotPlayerEvent {
    pub player: Player,
    pub target: Player,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerShotPlayerEvent {}
unsafe impl Sync for PlayerShotPlayerEvent {}

// 14
#[derive(Event)]
pub struct PlayerShotVehicleEvent {
    pub player: Player,
    pub target: Vehicle,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerShotVehicleEvent {}
unsafe impl Sync for PlayerShotVehicleEvent {}

// 15
#[derive(Event)]
pub struct PlayerShotObjectEvent {
    pub player: Player,
    pub target: Object,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerShotObjectEvent {}
unsafe impl Sync for PlayerShotObjectEvent {}

// 16
#[derive(Event)]
pub struct PlayerShotPlayerObjectEvent {
    pub player: Player,
    pub target: PlayerObject,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerShotPlayerObjectEvent {}
unsafe impl Sync for PlayerShotPlayerObjectEvent {}

// 17
#[derive(Event)]
pub struct PlayerScoreChangeEvent {
    pub player: Player,
    pub score: i32,
}

unsafe impl Send for PlayerScoreChangeEvent {}
unsafe impl Sync for PlayerScoreChangeEvent {}

// 18
#[derive(Event)]
pub struct PlayerNameChangeEvent {
    pub player: Player,
    pub old_name: String,
}

unsafe impl Send for PlayerNameChangeEvent {}
unsafe impl Sync for PlayerNameChangeEvent {}

// 19
#[derive(Event)]
pub struct PlayerInteriorChangeEvent {
    pub player: Player,
    pub new_interior: i32,
    pub old_interior: i32,
}

unsafe impl Send for PlayerInteriorChangeEvent {}
unsafe impl Sync for PlayerInteriorChangeEvent {}

// 20
#[derive(Event)]
pub struct PlayerStateChangeEvent {
    pub player: Player,
    pub new_state: PlayerState,
    pub old_state: PlayerState,
}

unsafe impl Send for PlayerStateChangeEvent {}
unsafe impl Sync for PlayerStateChangeEvent {}

// 21
#[derive(Event)]
pub struct PlayerKeyStateChangeEvent {
    pub player: Player,
    pub new_keys: i32,
    pub old_keys: i32,
}

unsafe impl Send for PlayerKeyStateChangeEvent {}
unsafe impl Sync for PlayerKeyStateChangeEvent {}

// 22
#[derive(Event)]
pub struct PlayerDeathEvent {
    pub player: Player,
    pub killer: Option<Player>,
    pub reason: i32,
}

unsafe impl Send for PlayerDeathEvent {}
unsafe impl Sync for PlayerDeathEvent {}

// 23
#[derive(Event)]
pub struct PlayerTakeDamageEvent {
    pub player: Player,
    pub from: Option<Player>,
    pub amount: f32,
    pub weapon: i32,
    pub part: BodyPart,
}

unsafe impl Send for PlayerTakeDamageEvent {}
unsafe impl Sync for PlayerTakeDamageEvent {}

// 24
#[derive(Event)]
pub struct PlayerGiveDamageEvent {
    pub player: Player,
    pub to: Player,
    pub amount: f32,
    pub weapon: i32,
    pub part: BodyPart,
}

unsafe impl Send for PlayerGiveDamageEvent {}
unsafe impl Sync for PlayerGiveDamageEvent {}

// 25
#[derive(Event)]
pub struct PlayerClickMapEvent {
    pub player: Player,
    pub pos: Vector3,
}

unsafe impl Send for PlayerClickMapEvent {}
unsafe impl Sync for PlayerClickMapEvent {}

// 26
#[derive(Event)]
pub struct PlayerClickPlayerEvent {
    pub player: Player,
    pub clicked: Player,
    pub source: PlayerClickSource,
}

unsafe impl Send for PlayerClickPlayerEvent {}
unsafe impl Sync for PlayerClickPlayerEvent {}

// 27
#[derive(Event)]
pub struct ClientCheckResponseEvent {
    pub player: Player,
    pub action_type: i32,
    pub address: i32,
    pub results: i32,
}

unsafe impl Send for ClientCheckResponseEvent {}
unsafe impl Sync for ClientCheckResponseEvent {}

// 28
#[derive(Event)]
pub struct PlayerUpdateEvent {
    pub player: Player,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerUpdateEvent {}
unsafe impl Sync for PlayerUpdateEvent {}

// 29
#[derive(Event)]
pub struct PlayerFinishedDownloadingEvent {
    pub player: Player,
}

unsafe impl Send for PlayerFinishedDownloadingEvent {}
unsafe impl Sync for PlayerFinishedDownloadingEvent {}

// 30
#[derive(Event)]
pub struct PlayerRequestDownloadEvent {
    pub player: Player,
    pub model_type: ModelDownloadType,
    pub checksum: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerRequestDownloadEvent {}
unsafe impl Sync for PlayerRequestDownloadEvent {}

// 31
#[derive(Event)]
pub struct PlayerGiveDamageActorEvent {
    pub player: Player,
    pub actor: Actor,
    pub amount: f32,
    pub weapon: i32,
    pub part: BodyPart,
}

unsafe impl Send for PlayerGiveDamageActorEvent {}
unsafe impl Sync for PlayerGiveDamageActorEvent {}

// 32
#[derive(Event)]
pub struct ActorStreamInEvent {
    pub actor: Actor,
    pub player: Player,
}

unsafe impl Send for ActorStreamInEvent {}
unsafe impl Sync for ActorStreamInEvent {}

// 33
#[derive(Event)]
pub struct ActorStreamOutEvent {
    pub actor: Actor,
    pub player: Player,
}

unsafe impl Send for ActorStreamOutEvent {}
unsafe impl Sync for ActorStreamOutEvent {}

// 34
#[derive(Event)]
pub struct PlayerEnterCheckpointEvent {
    pub player: Player,
}

unsafe impl Send for PlayerEnterCheckpointEvent {}
unsafe impl Sync for PlayerEnterCheckpointEvent {}

// 35
#[derive(Event)]
pub struct PlayerLeaveCheckpointEvent {
    pub player: Player,
}

unsafe impl Send for PlayerLeaveCheckpointEvent {}
unsafe impl Sync for PlayerLeaveCheckpointEvent {}

// 36
#[derive(Event)]
pub struct PlayerEnterRaceCheckpointEvent {
    pub player: Player,
}

unsafe impl Send for PlayerEnterRaceCheckpointEvent {}
unsafe impl Sync for PlayerEnterRaceCheckpointEvent {}

// 37
#[derive(Event)]
pub struct PlayerLeaveRaceCheckpointEvent {
    pub player: Player,
}

unsafe impl Send for PlayerLeaveRaceCheckpointEvent {}
unsafe impl Sync for PlayerLeaveRaceCheckpointEvent {}

// 38
#[derive(Event)]
pub struct PlayerRequestClassEvent {
    pub player: Player,
    pub class_id: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerRequestClassEvent {}
unsafe impl Sync for PlayerRequestClassEvent {}

// 39
#[derive(Event)]
pub struct DialogResponseEvent {
    pub player: Player,
    pub dialog_id: i32,
    pub response: DialogResponse,
    pub list_item: i32,
    pub input_text: String,
}

unsafe impl Send for DialogResponseEvent {}
unsafe impl Sync for DialogResponseEvent {}

// 40
#[derive(Event)]
pub struct PlayerEnterGangZoneEvent {
    pub player: Player,
    pub zone: GangZone,
}

unsafe impl Send for PlayerEnterGangZoneEvent {}
unsafe impl Sync for PlayerEnterGangZoneEvent {}

// 41
#[derive(Event)]
pub struct PlayerLeaveGangZoneEvent {
    pub player: Player,
    pub zone: GangZone,
}

unsafe impl Send for PlayerLeaveGangZoneEvent {}
unsafe impl Sync for PlayerLeaveGangZoneEvent {}

// 42
#[derive(Event)]
pub struct PlayerClickGangZoneEvent {
    pub player: Player,
    pub zone: GangZone,
}

unsafe impl Send for PlayerClickGangZoneEvent {}
unsafe impl Sync for PlayerClickGangZoneEvent {}

// 43
#[derive(Event)]
pub struct PlayerSelectedMenuRowEvent {
    pub player: Player,
    pub row: i32,
}

unsafe impl Send for PlayerSelectedMenuRowEvent {}
unsafe impl Sync for PlayerSelectedMenuRowEvent {}

// 44
#[derive(Event)]
pub struct PlayerExitedMenuEvent {
    pub player: Player,
}

unsafe impl Send for PlayerExitedMenuEvent {}
unsafe impl Sync for PlayerExitedMenuEvent {}

// 45
#[derive(Event)]
pub struct ObjectMovedEvent {
    pub object: Object,
}

unsafe impl Send for ObjectMovedEvent {}
unsafe impl Sync for ObjectMovedEvent {}

// 46
#[derive(Event)]
pub struct PlayerObjectMovedEvent {
    pub player: Player,
    pub object: PlayerObject,
}

unsafe impl Send for PlayerObjectMovedEvent {}
unsafe impl Sync for PlayerObjectMovedEvent {}

// 47
#[derive(Event)]
pub struct PlayerEditObjectEvent {
    pub player: Player,
    pub object: Object,
    pub response: ObjectEditResponse,
    pub offset: Vector3,
    pub rotation: Vector3,
}

unsafe impl Send for PlayerEditObjectEvent {}
unsafe impl Sync for PlayerEditObjectEvent {}

// 48
#[derive(Event)]
pub struct PlayerObjectEditedEvent {
    pub player: Player,
    pub object: PlayerObject,
    pub response: ObjectEditResponse,
    pub offset: Vector3,
    pub rotation: Vector3,
}

unsafe impl Send for PlayerObjectEditedEvent {}
unsafe impl Sync for PlayerObjectEditedEvent {}

// 49
#[derive(Event)]
pub struct PlayerEditAttachedObjectEvent {
    pub player: Player,
    pub index: i32,
    pub saved: bool,
    pub data: ObjectAttachmentSlotData,
}

unsafe impl Send for PlayerEditAttachedObjectEvent {}
unsafe impl Sync for PlayerEditAttachedObjectEvent {}

// 50
#[derive(Event)]
pub struct PlayerSelectObjectEvent {
    pub player: Player,
    pub object: Object,
    pub model: i32,
    pub position: Vector3,
}

unsafe impl Send for PlayerSelectObjectEvent {}
unsafe impl Sync for PlayerSelectObjectEvent {}

// 51
#[derive(Event)]
pub struct PlayerObjectSelectedEvent {
    pub player: Player,
    pub object: PlayerObject,
    pub model: i32,
    pub position: Vector3,
}

unsafe impl Send for PlayerObjectSelectedEvent {}
unsafe impl Sync for PlayerObjectSelectedEvent {}

// 52
#[derive(Event)]
pub struct PlayerPickUpPickupEvent {
    pub player: Player,
    pub pickup: Pickup,
}

unsafe impl Send for PlayerPickUpPickupEvent {}
unsafe impl Sync for PlayerPickUpPickupEvent {}

// 53
#[derive(Event)]
pub struct PlayerCancelTextDrawSelectionEvent {
    pub player: Player,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerCancelTextDrawSelectionEvent {}
unsafe impl Sync for PlayerCancelTextDrawSelectionEvent {}

// 54
#[derive(Event)]
pub struct PlayerCancelPlayerTextDrawSelectionEvent {
    pub player: Player,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for PlayerCancelPlayerTextDrawSelectionEvent {}
unsafe impl Sync for PlayerCancelPlayerTextDrawSelectionEvent {}

// 55
#[derive(Event)]
pub struct PlayerClickTextDrawEvent {
    pub player: Player,
    pub textdraw: TextDraw,
}

unsafe impl Send for PlayerClickTextDrawEvent {}
unsafe impl Sync for PlayerClickTextDrawEvent {}

// 56
#[derive(Event)]
pub struct PlayerClickPlayerTextDrawEvent {
    pub player: Player,
    pub textdraw: PlayerTextDraw,
}

unsafe impl Send for PlayerClickPlayerTextDrawEvent {}
unsafe impl Sync for PlayerClickPlayerTextDrawEvent {}

// 57
#[derive(Event)]
pub struct VehicleStreamInEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

unsafe impl Send for VehicleStreamInEvent {}
unsafe impl Sync for VehicleStreamInEvent {}

// 58
#[derive(Event)]
pub struct VehicleStreamOutEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

unsafe impl Send for VehicleStreamOutEvent {}
unsafe impl Sync for VehicleStreamOutEvent {}

// 59
#[derive(Event)]
pub struct VehicleDeathEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

unsafe impl Send for VehicleDeathEvent {}
unsafe impl Sync for VehicleDeathEvent {}

// 60
#[derive(Event)]
pub struct PlayerEnterVehicleEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub passenger: bool,
}

unsafe impl Send for PlayerEnterVehicleEvent {}
unsafe impl Sync for PlayerEnterVehicleEvent {}

// 61
#[derive(Event)]
pub struct PlayerExitVehicleEvent {
    pub player: Player,
    pub vehicle: Vehicle,
}

unsafe impl Send for PlayerExitVehicleEvent {}
unsafe impl Sync for PlayerExitVehicleEvent {}

// 62
#[derive(Event)]
pub struct VehicleDamageStatusUpdateEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

unsafe impl Send for VehicleDamageStatusUpdateEvent {}
unsafe impl Sync for VehicleDamageStatusUpdateEvent {}

// 63
#[derive(Event)]
pub struct VehiclePaintJobEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub paintjob: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for VehiclePaintJobEvent {}
unsafe impl Sync for VehiclePaintJobEvent {}

// 64
#[derive(Event)]
pub struct VehicleModEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub component: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for VehicleModEvent {}
unsafe impl Sync for VehicleModEvent {}

// 65
#[derive(Event)]
pub struct VehicleResprayEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub colour1: i32,
    pub colour2: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for VehicleResprayEvent {}
unsafe impl Sync for VehicleResprayEvent {}

// 66
#[derive(Event)]
pub struct EnterExitModShopEvent {
    pub player: Player,
    pub enterexit: bool,
    pub interior_id: i32,
}

unsafe impl Send for EnterExitModShopEvent {}
unsafe impl Sync for EnterExitModShopEvent {}

// 67
#[derive(Event)]
pub struct VehicleSpawnEvent {
    pub vehicle: Vehicle,
}

unsafe impl Send for VehicleSpawnEvent {}
unsafe impl Sync for VehicleSpawnEvent {}

// 68
#[derive(Event)]
pub struct UnoccupiedVehicleUpdateEvent {
    pub vehicle: Vehicle,
    pub player: Player,
    pub update_data: UnoccupiedVehicleUpdate,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for UnoccupiedVehicleUpdateEvent {}
unsafe impl Sync for UnoccupiedVehicleUpdateEvent {}

// 69
#[derive(Event)]
pub struct TrailerUpdateEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for TrailerUpdateEvent {}
unsafe impl Sync for TrailerUpdateEvent {}

// 70
#[derive(Event)]
pub struct VehicleSirenStateChangeEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub sirenstate: i32,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for VehicleSirenStateChangeEvent {}
unsafe impl Sync for VehicleSirenStateChangeEvent {}

// 71
#[derive(Event)]
pub struct RconCommandEvent {
    pub cmd: String,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for RconCommandEvent {}
unsafe impl Sync for RconCommandEvent {}

// 72
#[derive(Event)]
pub struct RconLoginAttemptEvent {
    pub ip: String,
    pub password: String,
    pub success: bool,
    pub handled: Rc<Cell<bool>>,
}

unsafe impl Send for RconLoginAttemptEvent {}
unsafe impl Sync for RconLoginAttemptEvent {}

#[derive(Event)]
pub struct TickEvent {
    pub elapsed: i32,
}

unsafe impl Send for TickEvent {}
unsafe impl Sync for TickEvent {}

/// ตัวจัดการเหตุการณ์และส่งต่อเข้าสู่ระบบ Bevy App (Event Dispatcher)
pub struct BevyEventDispatcher;

impl BevyEventDispatcher {
    /// สร้างอินสแตนซ์ใหม่ของ BevyEventDispatcher
    #[must_use]
    pub fn new() -> Self {
        BevyEventDispatcher
    }
}

impl Default for BevyEventDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Events for BevyEventDispatcher {
    fn on_player_request_spawn(&mut self, player: Player) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerRequestSpawnEvent {
                    player,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_spawn(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerSpawnEvent { player });
            }
        });
    }

    fn on_incoming_connection(&mut self, player: Player, ip_address: String, port: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(IncomingConnectionEvent {
                    player,
                    ip_address,
                    port,
                });
            }
        });
    }

    fn on_player_connect(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerConnectEvent { player });
            }
        });
    }

    fn on_player_disconnect(&mut self, player: Player, reason: PeerDisconnectReason) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerDisconnectEvent { player, reason });
            }
        });
    }

    fn on_player_stream_in(&mut self, player: Player, for_player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerStreamInEvent {
                    player,
                    for_player,
                });
            }
        });
    }

    fn on_player_stream_out(&mut self, player: Player, for_player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerStreamOutEvent {
                    player,
                    for_player,
                });
            }
        });
    }

    fn on_player_text(&mut self, player: Player, message: String) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerTextEvent {
                    player,
                    message,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_command_text(&mut self, player: Player, message: String) -> bool {
        let handled = Rc::new(Cell::new(false));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerCommandTextEvent {
                    player,
                    message,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_receive_packet(
        &mut self,
        player: Player,
        id: i32,
        data_ptr: *mut u8,
        data_len: i32,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(ReceivePacketEvent {
                    player,
                    id,
                    data_ptr,
                    data_len,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_receive_rpc(
        &mut self,
        player: Player,
        id: i32,
        data_ptr: *mut u8,
        data_len: i32,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(ReceiveRpcEvent {
                    player,
                    id,
                    data_ptr,
                    data_len,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_shot_missed(
        &mut self,
        player: Player,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerShotMissedEvent {
                    player,
                    weapon,
                    origin,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_shot_player(
        &mut self,
        player: Player,
        target: Player,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerShotPlayerEvent {
                    player,
                    target,
                    weapon,
                    origin,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_shot_vehicle(
        &mut self,
        player: Player,
        target: Vehicle,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerShotVehicleEvent {
                    player,
                    target,
                    weapon,
                    origin,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_shot_object(
        &mut self,
        player: Player,
        target: Object,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerShotObjectEvent {
                    player,
                    target,
                    weapon,
                    origin,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_shot_player_object(
        &mut self,
        player: Player,
        target: PlayerObject,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerShotPlayerObjectEvent {
                    player,
                    target,
                    weapon,
                    origin,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_score_change(&mut self, player: Player, score: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerScoreChangeEvent {
                    player,
                    score,
                });
            }
        });
    }

    fn on_player_name_change(&mut self, player: Player, old_name: String) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerNameChangeEvent {
                    player,
                    old_name,
                });
            }
        });
    }

    fn on_player_interior_change(&mut self, player: Player, new_interior: i32, old_interior: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerInteriorChangeEvent {
                    player,
                    new_interior,
                    old_interior,
                });
            }
        });
    }

    fn on_player_state_change(
        &mut self,
        player: Player,
        new_state: PlayerState,
        old_state: PlayerState,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerStateChangeEvent {
                    player,
                    new_state,
                    old_state,
                });
            }
        });
    }

    fn on_player_key_state_change(&mut self, player: Player, new_keys: i32, old_keys: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerKeyStateChangeEvent {
                    player,
                    new_keys,
                    old_keys,
                });
            }
        });
    }

    fn on_player_death(&mut self, player: Player, killer: Option<Player>, reason: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerDeathEvent {
                    player,
                    killer,
                    reason,
                });
            }
        });
    }

    fn on_player_take_damage(
        &mut self,
        player: Player,
        from: Option<Player>,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerTakeDamageEvent {
                    player,
                    from,
                    amount,
                    weapon,
                    part,
                });
            }
        });
    }

    fn on_player_give_damage(
        &mut self,
        player: Player,
        to: Player,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerGiveDamageEvent {
                    player,
                    to,
                    amount,
                    weapon,
                    part,
                });
            }
        });
    }

    fn on_player_click_map(&mut self, player: Player, pos: Vector3) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerClickMapEvent {
                    player,
                    pos,
                });
            }
        });
    }

    fn on_player_click_player(
        &mut self,
        player: Player,
        clicked: Player,
        source: PlayerClickSource,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerClickPlayerEvent {
                    player,
                    clicked,
                    source,
                });
            }
        });
    }

    fn on_client_check_response(
        &mut self,
        player: Player,
        action_type: i32,
        address: i32,
        results: i32,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(ClientCheckResponseEvent {
                    player,
                    action_type,
                    address,
                    results,
                });
            }
        });
    }

    fn on_player_update(&mut self, player: Player) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerUpdateEvent {
                    player,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_finished_downloading(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerFinishedDownloadingEvent { player });
            }
        });
    }

    fn on_player_request_download(
        &mut self,
        player: Player,
        model_type: ModelDownloadType,
        checksum: i32,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerRequestDownloadEvent {
                    player,
                    model_type,
                    checksum,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_give_damage_actor(
        &mut self,
        player: Player,
        actor: Actor,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerGiveDamageActorEvent {
                    player,
                    actor,
                    amount,
                    weapon,
                    part,
                });
            }
        });
    }

    fn on_actor_stream_in(&mut self, actor: Actor, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(ActorStreamInEvent {
                    actor,
                    player,
                });
            }
        });
    }

    fn on_actor_stream_out(&mut self, actor: Actor, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(ActorStreamOutEvent {
                    actor,
                    player,
                });
            }
        });
    }

    fn on_player_enter_checkpoint(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerEnterCheckpointEvent { player });
            }
        });
    }

    fn on_player_leave_checkpoint(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerLeaveCheckpointEvent { player });
            }
        });
    }

    fn on_player_enter_race_checkpoint(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerEnterRaceCheckpointEvent { player });
            }
        });
    }

    fn on_player_leave_race_checkpoint(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerLeaveRaceCheckpointEvent { player });
            }
        });
    }

    fn on_player_request_class(&mut self, player: Player, class_id: i32) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerRequestClassEvent {
                    player,
                    class_id,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_dialog_response(
        &mut self,
        player: Player,
        dialog_id: i32,
        response: DialogResponse,
        list_item: i32,
        input_text: String,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(DialogResponseEvent {
                    player,
                    dialog_id,
                    response,
                    list_item,
                    input_text,
                });
            }
        });
    }

    fn on_player_enter_gang_zone(&mut self, player: Player, zone: GangZone) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerEnterGangZoneEvent {
                    player,
                    zone,
                });
            }
        });
    }

    fn on_player_leave_gang_zone(&mut self, player: Player, zone: GangZone) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerLeaveGangZoneEvent {
                    player,
                    zone,
                });
            }
        });
    }

    fn on_player_click_gang_zone(&mut self, player: Player, zone: GangZone) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerClickGangZoneEvent {
                    player,
                    zone,
                });
            }
        });
    }

    fn on_player_selected_menu_row(&mut self, player: Player, row: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerSelectedMenuRowEvent {
                    player,
                    row,
                });
            }
        });
    }

    fn on_player_exited_menu(&mut self, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerExitedMenuEvent { player });
            }
        });
    }

    fn on_object_moved(&mut self, object: Object) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(ObjectMovedEvent { object });
            }
        });
    }

    fn on_player_object_moved(&mut self, player: Player, object: PlayerObject) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerObjectMovedEvent {
                    player,
                    object,
                });
            }
        });
    }

    fn on_player_edit_object(
        &mut self,
        player: Player,
        object: Object,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerEditObjectEvent {
                    player,
                    object,
                    response,
                    offset,
                    rotation,
                });
            }
        });
    }

    fn on_player_object_edited(
        &mut self,
        player: Player,
        object: PlayerObject,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerObjectEditedEvent {
                    player,
                    object,
                    response,
                    offset,
                    rotation,
                });
            }
        });
    }

    fn on_player_edit_attached_object(
        &mut self,
        player: Player,
        index: i32,
        saved: bool,
        data: ObjectAttachmentSlotData,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerEditAttachedObjectEvent {
                    player,
                    index,
                    saved,
                    data,
                });
            }
        });
    }

    fn on_player_select_object(
        &mut self,
        player: Player,
        object: Object,
        model: i32,
        position: Vector3,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerSelectObjectEvent {
                    player,
                    object,
                    model,
                    position,
                });
            }
        });
    }

    fn on_player_object_selected(
        &mut self,
        player: Player,
        object: PlayerObject,
        model: i32,
        position: Vector3,
    ) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerObjectSelectedEvent {
                    player,
                    object,
                    model,
                    position,
                });
            }
        });
    }

    fn on_player_pick_up_pickup(&mut self, player: Player, pickup: Pickup) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerPickUpPickupEvent {
                    player,
                    pickup,
                });
            }
        });
    }

    fn on_player_cancel_text_draw_selection(&mut self, player: Player) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerCancelTextDrawSelectionEvent {
                    player,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_cancel_player_text_draw_selection(&mut self, player: Player) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerCancelPlayerTextDrawSelectionEvent {
                    player,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_player_click_text_draw(&mut self, player: Player, textdraw: TextDraw) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerClickTextDrawEvent {
                    player,
                    textdraw,
                });
            }
        });
    }

    fn on_player_click_player_text_draw(&mut self, player: Player, textdraw: PlayerTextDraw) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerClickPlayerTextDrawEvent {
                    player,
                    textdraw,
                });
            }
        });
    }

    fn on_vehicle_stream_in(&mut self, vehicle: Vehicle, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleStreamInEvent {
                    vehicle,
                    player,
                });
            }
        });
    }

    fn on_vehicle_stream_out(&mut self, vehicle: Vehicle, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleStreamOutEvent {
                    vehicle,
                    player,
                });
            }
        });
    }

    fn on_vehicle_death(&mut self, vehicle: Vehicle, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleDeathEvent {
                    vehicle,
                    player,
                });
            }
        });
    }

    fn on_player_enter_vehicle(&mut self, player: Player, vehicle: Vehicle, passenger: bool) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerEnterVehicleEvent {
                    player,
                    vehicle,
                    passenger,
                });
            }
        });
    }

    fn on_player_exit_vehicle(&mut self, player: Player, vehicle: Vehicle) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(PlayerExitVehicleEvent {
                    player,
                    vehicle,
                });
            }
        });
    }

    fn on_vehicle_damage_status_update(&mut self, vehicle: Vehicle, player: Player) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleDamageStatusUpdateEvent {
                    vehicle,
                    player,
                });
            }
        });
    }

    fn on_vehicle_paint_job(&mut self, player: Player, vehicle: Vehicle, paintjob: i32) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehiclePaintJobEvent {
                    player,
                    vehicle,
                    paintjob,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_vehicle_mod(&mut self, player: Player, vehicle: Vehicle, component: i32) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleModEvent {
                    player,
                    vehicle,
                    component,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_vehicle_respray(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        colour1: i32,
        colour2: i32,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleResprayEvent {
                    player,
                    vehicle,
                    colour1,
                    colour2,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_enter_exit_mod_shop(&mut self, player: Player, enterexit: bool, interior_id: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(EnterExitModShopEvent {
                    player,
                    enterexit,
                    interior_id,
                });
            }
        });
    }

    fn on_vehicle_spawn(&mut self, vehicle: Vehicle) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleSpawnEvent { vehicle });
            }
        });
    }

    fn on_unoccupied_vehicle_update(
        &mut self,
        vehicle: Vehicle,
        player: Player,
        update_data: UnoccupiedVehicleUpdate,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(UnoccupiedVehicleUpdateEvent {
                    vehicle,
                    player,
                    update_data,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_trailer_update(&mut self, player: Player, vehicle: Vehicle) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(TrailerUpdateEvent {
                    player,
                    vehicle,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_vehicle_siren_state_change(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        sirenstate: i32,
    ) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(VehicleSirenStateChangeEvent {
                    player,
                    vehicle,
                    sirenstate,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_rcon_command(&mut self, cmd: String) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(RconCommandEvent {
                    cmd,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_rcon_login_attempt(&mut self, ip: String, password: String, success: bool) -> bool {
        let handled = Rc::new(Cell::new(true));
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(RconLoginAttemptEvent {
                    ip,
                    password,
                    success,
                    handled: Rc::clone(&handled),
                });
            }
        });
        handled.get()
    }

    fn on_tick(&mut self, elapsed: i32) {
        crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.world_mut().trigger(TickEvent { elapsed });
            }
        });
    }
}
