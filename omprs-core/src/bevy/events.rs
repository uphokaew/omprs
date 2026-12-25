//! Bevy ECS event definitions mirroring open.mp C-API callbacks.

use super::EventReturn;
use crate::actors::Actor;
use crate::dialogs::DialogResponse;
use crate::gangzones::GangZone;
use crate::pickups::Pickup;
use crate::models::ModelDownloadType;
use crate::npc::NPC;
use crate::objects::{Object, ObjectAttachmentSlotData, ObjectEditResponse, PlayerObject};
use crate::players::{BodyPart, Player, PlayerClickSource, PlayerState, PlayerWeapon};
use crate::textdraws::{PlayerTextDraw, TextDraw};
use crate::types::network::PeerDisconnectReason;
use crate::types::vector::Vector3;
use crate::vehicles::{UnoccupiedVehicleUpdate, Vehicle};
use bevy_ecs::event::Event;

#[derive(Event, Clone)]
pub struct ConsoleTextEvent {
    pub command: String,
    pub parameters: String,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcFinishMoveEvent {
    pub npc: NPC,
}

#[derive(Event, Clone)]
pub struct NpcCreateEvent {
    pub npc: NPC,
}

#[derive(Event, Clone)]
pub struct NpcDestroyEvent {
    pub npc: NPC,
}

#[derive(Event, Clone)]
pub struct NpcWeaponStateChangeEvent {
    pub npc: NPC,
    pub new_state: i32,
    pub old_state: i32,
}

#[derive(Event, Clone)]
pub struct NpcTakeDamageEvent {
    pub npc: NPC,
    pub damager: Option<Player>,
    pub damage: f32,
    pub weapon: i32,
    pub body_part: BodyPart,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcGiveDamageEvent {
    pub npc: NPC,
    pub damaged: Player,
    pub damage: f32,
    pub weapon: i32,
    pub body_part: BodyPart,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcDeathEvent {
    pub npc: NPC,
    pub killer: Option<Player>,
    pub reason: i32,
}

#[derive(Event, Clone)]
pub struct NpcSpawnEvent {
    pub npc: NPC,
}

#[derive(Event, Clone)]
pub struct NpcRespawnEvent {
    pub npc: NPC,
}

#[derive(Event, Clone)]
pub struct NpcPlaybackStartEvent {
    pub npc: NPC,
    pub record_id: i32,
}

#[derive(Event, Clone)]
pub struct NpcPlaybackEndEvent {
    pub npc: NPC,
    pub record_id: i32,
}

#[derive(Event, Clone)]
pub struct NpcShotMissedEvent {
    pub npc: NPC,
    pub weapon: PlayerWeapon,
    pub offset: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcShotPlayerEvent {
    pub npc: NPC,
    pub player: Player,
    pub weapon: PlayerWeapon,
    pub offset: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcShotNpcEvent {
    pub npc: NPC,
    pub npc_target: NPC,
    pub weapon: PlayerWeapon,
    pub offset: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct NpcShotVehicleEvent {
    pub npc: NPC,
    pub vehicle: Vehicle,
    pub weapon: PlayerWeapon,
    pub offset: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct NpcShotObjectEvent {
    pub npc: NPC,
    pub object: Object,
    pub weapon: PlayerWeapon,
    pub offset: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct NpcShotPlayerObjectEvent {
    pub npc: NPC,
    pub object: PlayerObject,
    pub weapon: PlayerWeapon,
    pub offset: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcFinishNodePointEvent {
    pub npc: NPC,
    pub node_id: i32,
    pub point_id: i32,
}

#[derive(Event, Clone)]
pub struct NpcFinishNodeEvent {
    pub npc: NPC,
    pub node_id: i32,
}

#[derive(Event, Clone)]
pub struct NpcChangeNodeEvent {
    pub npc: NPC,
    pub new_node_id: i32,
    pub old_node_id: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct NpcFinishMovePathEvent {
    pub npc: NPC,
    pub path_id: i32,
}

#[derive(Event, Clone)]
pub struct NpcFinishMovePathPointEvent {
    pub npc: NPC,
    pub path_id: i32,
    pub point_id: i32,
}

#[derive(Event)]
pub struct PlayerRequestSpawnEvent {
    pub player: Player,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Debug, Clone)]
pub struct PlayerSpawnEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct IncomingConnectionEvent {
    pub player: Player,
    pub ip_address: String,
    pub port: i32,
}

#[derive(Event, Debug, Clone)]
pub struct PlayerConnectEvent {
    pub player: Player,
}

#[derive(Event, Debug, Clone)]
pub struct PlayerDisconnectEvent {
    pub player: Player,
    pub reason: PeerDisconnectReason,
}

#[derive(Event)]
pub struct PlayerStreamInEvent {
    pub player: Player,
    pub for_player: Player,
}

#[derive(Event)]
pub struct PlayerStreamOutEvent {
    pub player: Player,
    pub for_player: Player,
}

#[derive(Event, Clone)]
pub struct PlayerTextEvent {
    pub player: Player,
    pub message: String,
    pub handled: EventReturn<bool>,
}

#[derive(Event, Clone)]
pub struct PlayerCommandTextEvent {
    pub player: Player,
    pub message: String,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct ReceivePacketEvent {
    pub player: Player,
    pub id: i32,
    pub data_ptr: *mut u8,
    pub data_len: i32,
    pub handled: EventReturn<bool>,
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
// `data_ptr` is only valid during synchronous event dispatch on the main thread.
unsafe impl Send for ReceivePacketEvent {}
unsafe impl Sync for ReceivePacketEvent {}

#[derive(Event)]
pub struct ReceiveRpcEvent {
    pub player: Player,
    pub id: i32,
    pub data_ptr: *mut u8,
    pub data_len: i32,
    pub handled: EventReturn<bool>,
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
// `data_ptr` is only valid during synchronous event dispatch on the main thread.
unsafe impl Send for ReceiveRpcEvent {}
unsafe impl Sync for ReceiveRpcEvent {}

#[derive(Event)]
pub struct PlayerShotMissedEvent {
    pub player: Player,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerShotPlayerEvent {
    pub player: Player,
    pub target: Player,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerShotVehicleEvent {
    pub player: Player,
    pub target: Vehicle,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerShotObjectEvent {
    pub player: Player,
    pub target: Object,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerShotPlayerObjectEvent {
    pub player: Player,
    pub target: PlayerObject,
    pub weapon: PlayerWeapon,
    pub origin: Vector3,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerScoreChangeEvent {
    pub player: Player,
    pub score: i32,
}

#[derive(Event)]
pub struct PlayerNameChangeEvent {
    pub player: Player,
    pub old_name: String,
}

#[derive(Event)]
pub struct PlayerInteriorChangeEvent {
    pub player: Player,
    pub new_interior: i32,
    pub old_interior: i32,
}

#[derive(Event)]
pub struct PlayerStateChangeEvent {
    pub player: Player,
    pub new_state: PlayerState,
    pub old_state: PlayerState,
}

#[derive(Event)]
pub struct PlayerKeyStateChangeEvent {
    pub player: Player,
    pub new_keys: i32,
    pub old_keys: i32,
}

#[derive(Event)]
pub struct PlayerDeathEvent {
    pub player: Player,
    pub killer: Option<Player>,
    pub reason: i32,
}

#[derive(Event)]
pub struct PlayerTakeDamageEvent {
    pub player: Player,
    pub from: Option<Player>,
    pub amount: f32,
    pub weapon: i32,
    pub part: BodyPart,
}

#[derive(Event)]
pub struct PlayerGiveDamageEvent {
    pub player: Player,
    pub to: Player,
    pub amount: f32,
    pub weapon: i32,
    pub part: BodyPart,
}

#[derive(Event)]
pub struct PlayerClickMapEvent {
    pub player: Player,
    pub pos: Vector3,
}

#[derive(Event)]
pub struct PlayerClickPlayerEvent {
    pub player: Player,
    pub clicked: Player,
    pub source: PlayerClickSource,
}

#[derive(Event)]
pub struct ClientCheckResponseEvent {
    pub player: Player,
    pub action_type: i32,
    pub address: i32,
    pub results: i32,
}

#[derive(Event)]
pub struct PlayerUpdateEvent {
    pub player: Player,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerFinishedDownloadingEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerRequestDownloadEvent {
    pub player: Player,
    pub model_type: ModelDownloadType,
    pub checksum: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerGiveDamageActorEvent {
    pub player: Player,
    pub actor: Actor,
    pub amount: f32,
    pub weapon: i32,
    pub part: BodyPart,
}

#[derive(Event)]
pub struct ActorStreamInEvent {
    pub actor: Actor,
    pub player: Player,
}

#[derive(Event)]
pub struct ActorStreamOutEvent {
    pub actor: Actor,
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerEnterCheckpointEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerLeaveCheckpointEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerEnterRaceCheckpointEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerLeaveRaceCheckpointEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerRequestClassEvent {
    pub player: Player,
    pub class_id: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct DialogResponseEvent {
    pub player: Player,
    pub dialog_id: i32,
    pub response: DialogResponse,
    pub list_item: i32,
    pub input_text: String,
}

#[derive(Event)]
pub struct PlayerEnterGangZoneEvent {
    pub player: Player,
    pub zone: GangZone,
}

#[derive(Event)]
pub struct PlayerLeaveGangZoneEvent {
    pub player: Player,
    pub zone: GangZone,
}

#[derive(Event)]
pub struct PlayerClickGangZoneEvent {
    pub player: Player,
    pub zone: GangZone,
}

#[derive(Event)]
pub struct PlayerSelectedMenuRowEvent {
    pub player: Player,
    pub row: i32,
}

#[derive(Event)]
pub struct PlayerExitedMenuEvent {
    pub player: Player,
}

#[derive(Event)]
pub struct ObjectMovedEvent {
    pub object: Object,
}

#[derive(Event)]
pub struct PlayerObjectMovedEvent {
    pub player: Player,
    pub object: PlayerObject,
}

#[derive(Event)]
pub struct PlayerEditObjectEvent {
    pub player: Player,
    pub object: Object,
    pub response: ObjectEditResponse,
    pub offset: Vector3,
    pub rotation: Vector3,
}

#[derive(Event)]
pub struct PlayerObjectEditedEvent {
    pub player: Player,
    pub object: PlayerObject,
    pub response: ObjectEditResponse,
    pub offset: Vector3,
    pub rotation: Vector3,
}

#[derive(Event)]
pub struct PlayerEditAttachedObjectEvent {
    pub player: Player,
    pub index: i32,
    pub saved: bool,
    pub data: ObjectAttachmentSlotData,
}

#[derive(Event)]
pub struct PlayerSelectObjectEvent {
    pub player: Player,
    pub object: Object,
    pub model: i32,
    pub position: Vector3,
}

#[derive(Event)]
pub struct PlayerObjectSelectedEvent {
    pub player: Player,
    pub object: PlayerObject,
    pub model: i32,
    pub position: Vector3,
}

#[derive(Event)]
pub struct PlayerPickUpPickupEvent {
    pub player: Player,
    pub pickup: Pickup,
}

#[derive(Event)]
pub struct PlayerCancelTextDrawSelectionEvent {
    pub player: Player,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerCancelPlayerTextDrawSelectionEvent {
    pub player: Player,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct PlayerClickTextDrawEvent {
    pub player: Player,
    pub textdraw: TextDraw,
}

#[derive(Event)]
pub struct PlayerClickPlayerTextDrawEvent {
    pub player: Player,
    pub textdraw: PlayerTextDraw,
}

#[derive(Event)]
pub struct VehicleStreamInEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

#[derive(Event)]
pub struct VehicleStreamOutEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

#[derive(Event)]
pub struct VehicleDeathEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

#[derive(Event)]
pub struct PlayerEnterVehicleEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub passenger: bool,
}

#[derive(Event)]
pub struct PlayerExitVehicleEvent {
    pub player: Player,
    pub vehicle: Vehicle,
}

#[derive(Event)]
pub struct VehicleDamageStatusUpdateEvent {
    pub vehicle: Vehicle,
    pub player: Player,
}

#[derive(Event)]
pub struct VehiclePaintJobEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub paintjob: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct VehicleModEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub component: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct VehicleResprayEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub colour1: i32,
    pub colour2: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct EnterExitModShopEvent {
    pub player: Player,
    pub enterexit: bool,
    pub interior_id: i32,
}

#[derive(Event)]
pub struct VehicleSpawnEvent {
    pub vehicle: Vehicle,
}

#[derive(Event)]
pub struct UnoccupiedVehicleUpdateEvent {
    pub vehicle: Vehicle,
    pub player: Player,
    pub update_data: UnoccupiedVehicleUpdate,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct TrailerUpdateEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct VehicleSirenStateChangeEvent {
    pub player: Player,
    pub vehicle: Vehicle,
    pub sirenstate: i32,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct RconCommandEvent {
    pub cmd: String,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct RconLoginAttemptEvent {
    pub ip: String,
    pub password: String,
    pub success: bool,
    pub handled: EventReturn<bool>,
}

#[derive(Event)]
pub struct TickEvent {
    pub elapsed: i32,
}

