//! ระบบการเชื่อมต่อและส่งผ่านเหตุการณ์ Bevy (Bevy Event Bridge & Dispatcher)
//!
//! ทำหน้าที่แปลงเหตุการณ์ระดับล่าง (FFI Callbacks) จากเซิร์ฟเวอร์ open.mp
//! ไปเป็นเหตุการณ์ของ Bevy ECS Event ที่ปลอดภัย ปราศจากพอยน์เตอร์ที่ไม่ปลอดภัย (Raw Pointers)
//! และทำงานร่วมกับ Observers ของ Bevy ได้อย่างเป็นระบบ

use crate::actors::Actor;
use crate::dialogs::DialogResponse;
use crate::events::Events;
use crate::gangzones::GangZone;
use crate::models::ModelDownloadType;
use crate::npc::NPC;
use crate::objects::{Object, ObjectAttachmentSlotData, ObjectEditResponse, PlayerObject};
use crate::pickups::Pickup;
use crate::players::{BodyPart, Player, PlayerClickSource, PlayerState, PlayerWeapon};
use crate::textdraws::{PlayerTextDraw, TextDraw};
use crate::types::network::PeerDisconnectReason;
use crate::types::vector::Vector3;
use crate::vehicles::{UnoccupiedVehicleUpdate, Vehicle};
use bevy_ecs::event::Event;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone)]
pub struct EventReturn<T>(Arc<Mutex<T>>);

impl<T> std::fmt::Debug for EventReturn<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventReturn").finish()
    }
}

impl<T: Copy> EventReturn<T> {
    pub fn new(val: T) -> Self {
        Self(Arc::new(Mutex::new(val)))
    }
    pub fn get(&self) -> T {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn set(&self, val: T) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = val;
    }
}

// SAFETY: Bevy ECS requires `Component` and `Event` types to implement `Send + Sync`.
// `omprs` disables Bevy's multi-threaded scheduler (`default-features = false`) and executes
// all callbacks and systems strictly on the single-threaded open.mp main loop.
// These C++ handle wrappers must never be sent to or dereferenced from another thread.
unsafe impl Send for Player {}
unsafe impl Sync for Player {}
impl bevy_ecs::component::Component for Player {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Vehicle {}
unsafe impl Sync for Vehicle {}
impl bevy_ecs::component::Component for Vehicle {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Actor {}
unsafe impl Sync for Actor {}
impl bevy_ecs::component::Component for Actor {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for NPC {}
unsafe impl Sync for NPC {}
impl bevy_ecs::component::Component for NPC {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Object {}
unsafe impl Sync for Object {}
impl bevy_ecs::component::Component for Object {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for PlayerObject {}
unsafe impl Sync for PlayerObject {}
impl bevy_ecs::component::Component for PlayerObject {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Pickup {}
unsafe impl Sync for Pickup {}
impl bevy_ecs::component::Component for Pickup {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}
// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for TextDraw {}
unsafe impl Sync for TextDraw {}
// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for PlayerTextDraw {}
unsafe impl Sync for PlayerTextDraw {}
// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for GangZone {}
unsafe impl Sync for GangZone {}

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

/// ตัวจัดการเหตุการณ์และส่งต่อเข้าสู่ระบบ Bevy App (Event Dispatcher)
/// ส่งข้อมูลเหตุการณ์ Event เข้าสู่ Bevy App World
#[inline]
fn trigger_event<E: Event>(event: E)
where
    for<'a> <E as Event>::Trigger<'a>: std::default::Default,
{
    crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
        if let Some(app) = app_opt.as_mut() {
            app.world_mut().trigger(event);
        }
    });
}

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
        let handled = EventReturn::new(true);
        trigger_event(PlayerRequestSpawnEvent {
            player,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_spawn(&mut self, player: Player) {
        trigger_event(PlayerSpawnEvent { player });
    }

    fn on_incoming_connection(&mut self, player: Player, ip_address: String, port: i32) {
        trigger_event(IncomingConnectionEvent {
            player,
            ip_address,
            port,
        });
    }

    fn on_player_connect(&mut self, player: Player) {
        trigger_event(PlayerConnectEvent { player });
    }

    fn on_player_disconnect(&mut self, player: Player, reason: PeerDisconnectReason) {
        trigger_event(PlayerDisconnectEvent { player, reason });
    }

    fn on_player_stream_in(&mut self, player: Player, for_player: Player) {
        trigger_event(PlayerStreamInEvent { player, for_player });
    }

    fn on_player_stream_out(&mut self, player: Player, for_player: Player) {
        trigger_event(PlayerStreamOutEvent { player, for_player });
    }

    fn on_player_text(&mut self, player: Player, message: String) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerTextEvent {
            player,
            message,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_command_text(&mut self, player: Player, message: String) -> bool {
        let handled = EventReturn::new(false);
        trigger_event(PlayerCommandTextEvent {
            player,
            message,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(ReceivePacketEvent {
            player,
            id,
            data_ptr,
            data_len,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(ReceiveRpcEvent {
            player,
            id,
            data_ptr,
            data_len,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_shot_missed(
        &mut self,
        player: Player,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerShotMissedEvent {
            player,
            weapon,
            origin,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(PlayerShotPlayerEvent {
            player,
            target,
            weapon,
            origin,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(PlayerShotVehicleEvent {
            player,
            target,
            weapon,
            origin,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(PlayerShotObjectEvent {
            player,
            target,
            weapon,
            origin,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(PlayerShotPlayerObjectEvent {
            player,
            target,
            weapon,
            origin,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_score_change(&mut self, player: Player, score: i32) {
        trigger_event(PlayerScoreChangeEvent { player, score });
    }

    fn on_player_name_change(&mut self, player: Player, old_name: String) {
        trigger_event(PlayerNameChangeEvent { player, old_name });
    }

    fn on_player_interior_change(&mut self, player: Player, new_interior: i32, old_interior: i32) {
        trigger_event(PlayerInteriorChangeEvent {
            player,
            new_interior,
            old_interior,
        });
    }

    fn on_player_state_change(
        &mut self,
        player: Player,
        new_state: PlayerState,
        old_state: PlayerState,
    ) {
        trigger_event(PlayerStateChangeEvent {
            player,
            new_state,
            old_state,
        });
    }

    fn on_player_key_state_change(&mut self, player: Player, new_keys: i32, old_keys: i32) {
        trigger_event(PlayerKeyStateChangeEvent {
            player,
            new_keys,
            old_keys,
        });
    }

    fn on_player_death(&mut self, player: Player, killer: Option<Player>, reason: i32) {
        trigger_event(PlayerDeathEvent {
            player,
            killer,
            reason,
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
        trigger_event(PlayerTakeDamageEvent {
            player,
            from,
            amount,
            weapon,
            part,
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
        trigger_event(PlayerGiveDamageEvent {
            player,
            to,
            amount,
            weapon,
            part,
        });
    }

    fn on_player_click_map(&mut self, player: Player, pos: Vector3) {
        trigger_event(PlayerClickMapEvent { player, pos });
    }

    fn on_player_click_player(
        &mut self,
        player: Player,
        clicked: Player,
        source: PlayerClickSource,
    ) {
        trigger_event(PlayerClickPlayerEvent {
            player,
            clicked,
            source,
        });
    }

    fn on_client_check_response(
        &mut self,
        player: Player,
        action_type: i32,
        address: i32,
        results: i32,
    ) {
        trigger_event(ClientCheckResponseEvent {
            player,
            action_type,
            address,
            results,
        });
    }

    fn on_player_update(&mut self, player: Player) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerUpdateEvent {
            player,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_finished_downloading(&mut self, player: Player) {
        trigger_event(PlayerFinishedDownloadingEvent { player });
    }

    fn on_player_request_download(
        &mut self,
        player: Player,
        model_type: ModelDownloadType,
        checksum: i32,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerRequestDownloadEvent {
            player,
            model_type,
            checksum,
            handled: handled.clone(),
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
        trigger_event(PlayerGiveDamageActorEvent {
            player,
            actor,
            amount,
            weapon,
            part,
        });
    }

    fn on_actor_stream_in(&mut self, actor: Actor, player: Player) {
        trigger_event(ActorStreamInEvent { actor, player });
    }

    fn on_actor_stream_out(&mut self, actor: Actor, player: Player) {
        trigger_event(ActorStreamOutEvent { actor, player });
    }

    fn on_player_enter_checkpoint(&mut self, player: Player) {
        trigger_event(PlayerEnterCheckpointEvent { player });
    }

    fn on_player_leave_checkpoint(&mut self, player: Player) {
        trigger_event(PlayerLeaveCheckpointEvent { player });
    }

    fn on_player_enter_race_checkpoint(&mut self, player: Player) {
        trigger_event(PlayerEnterRaceCheckpointEvent { player });
    }

    fn on_player_leave_race_checkpoint(&mut self, player: Player) {
        trigger_event(PlayerLeaveRaceCheckpointEvent { player });
    }

    fn on_player_request_class(&mut self, player: Player, class_id: i32) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerRequestClassEvent {
            player,
            class_id,
            handled: handled.clone(),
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
        trigger_event(DialogResponseEvent {
            player,
            dialog_id,
            response,
            list_item,
            input_text,
        });
    }

    fn on_player_enter_gang_zone(&mut self, player: Player, zone: GangZone) {
        trigger_event(PlayerEnterGangZoneEvent { player, zone });
    }

    fn on_player_leave_gang_zone(&mut self, player: Player, zone: GangZone) {
        trigger_event(PlayerLeaveGangZoneEvent { player, zone });
    }

    fn on_player_click_gang_zone(&mut self, player: Player, zone: GangZone) {
        trigger_event(PlayerClickGangZoneEvent { player, zone });
    }

    fn on_player_selected_menu_row(&mut self, player: Player, row: i32) {
        trigger_event(PlayerSelectedMenuRowEvent { player, row });
    }

    fn on_player_exited_menu(&mut self, player: Player) {
        trigger_event(PlayerExitedMenuEvent { player });
    }

    fn on_object_moved(&mut self, object: Object) {
        trigger_event(ObjectMovedEvent { object });
    }

    fn on_player_object_moved(&mut self, player: Player, object: PlayerObject) {
        trigger_event(PlayerObjectMovedEvent { player, object });
    }

    fn on_player_edit_object(
        &mut self,
        player: Player,
        object: Object,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
        trigger_event(PlayerEditObjectEvent {
            player,
            object,
            response,
            offset,
            rotation,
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
        trigger_event(PlayerObjectEditedEvent {
            player,
            object,
            response,
            offset,
            rotation,
        });
    }

    fn on_player_edit_attached_object(
        &mut self,
        player: Player,
        index: i32,
        saved: bool,
        data: ObjectAttachmentSlotData,
    ) {
        trigger_event(PlayerEditAttachedObjectEvent {
            player,
            index,
            saved,
            data,
        });
    }

    fn on_player_select_object(
        &mut self,
        player: Player,
        object: Object,
        model: i32,
        position: Vector3,
    ) {
        trigger_event(PlayerSelectObjectEvent {
            player,
            object,
            model,
            position,
        });
    }

    fn on_player_object_selected(
        &mut self,
        player: Player,
        object: PlayerObject,
        model: i32,
        position: Vector3,
    ) {
        trigger_event(PlayerObjectSelectedEvent {
            player,
            object,
            model,
            position,
        });
    }

    fn on_player_pick_up_pickup(&mut self, player: Player, pickup: Pickup) {
        trigger_event(PlayerPickUpPickupEvent { player, pickup });
    }

    fn on_player_cancel_text_draw_selection(&mut self, player: Player) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerCancelTextDrawSelectionEvent {
            player,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_cancel_player_text_draw_selection(&mut self, player: Player) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(PlayerCancelPlayerTextDrawSelectionEvent {
            player,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_player_click_text_draw(&mut self, player: Player, textdraw: TextDraw) {
        trigger_event(PlayerClickTextDrawEvent { player, textdraw });
    }

    fn on_player_click_player_text_draw(&mut self, player: Player, textdraw: PlayerTextDraw) {
        trigger_event(PlayerClickPlayerTextDrawEvent { player, textdraw });
    }

    fn on_vehicle_stream_in(&mut self, vehicle: Vehicle, player: Player) {
        trigger_event(VehicleStreamInEvent { vehicle, player });
    }

    fn on_vehicle_stream_out(&mut self, vehicle: Vehicle, player: Player) {
        trigger_event(VehicleStreamOutEvent { vehicle, player });
    }

    fn on_vehicle_death(&mut self, vehicle: Vehicle, player: Player) {
        trigger_event(VehicleDeathEvent { vehicle, player });
    }

    fn on_player_enter_vehicle(&mut self, player: Player, vehicle: Vehicle, passenger: bool) {
        trigger_event(PlayerEnterVehicleEvent {
            player,
            vehicle,
            passenger,
        });
    }

    fn on_player_exit_vehicle(&mut self, player: Player, vehicle: Vehicle) {
        trigger_event(PlayerExitVehicleEvent { player, vehicle });
    }

    fn on_vehicle_damage_status_update(&mut self, vehicle: Vehicle, player: Player) {
        trigger_event(VehicleDamageStatusUpdateEvent { vehicle, player });
    }

    fn on_vehicle_paint_job(&mut self, player: Player, vehicle: Vehicle, paintjob: i32) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(VehiclePaintJobEvent {
            player,
            vehicle,
            paintjob,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_vehicle_mod(&mut self, player: Player, vehicle: Vehicle, component: i32) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(VehicleModEvent {
            player,
            vehicle,
            component,
            handled: handled.clone(),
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
        let handled = EventReturn::new(true);
        trigger_event(VehicleResprayEvent {
            player,
            vehicle,
            colour1,
            colour2,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_enter_exit_mod_shop(&mut self, player: Player, enterexit: bool, interior_id: i32) {
        trigger_event(EnterExitModShopEvent {
            player,
            enterexit,
            interior_id,
        });
    }

    fn on_vehicle_spawn(&mut self, vehicle: Vehicle) {
        trigger_event(VehicleSpawnEvent { vehicle });
    }

    fn on_unoccupied_vehicle_update(
        &mut self,
        vehicle: Vehicle,
        player: Player,
        update_data: UnoccupiedVehicleUpdate,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(UnoccupiedVehicleUpdateEvent {
            vehicle,
            player,
            update_data,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_trailer_update(&mut self, player: Player, vehicle: Vehicle) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(TrailerUpdateEvent {
            player,
            vehicle,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_vehicle_siren_state_change(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        sirenstate: i32,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(VehicleSirenStateChangeEvent {
            player,
            vehicle,
            sirenstate,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_rcon_command(&mut self, cmd: String) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(RconCommandEvent {
            cmd,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_console_text(&mut self, command: String, parameters: String) -> bool {
        let handled = EventReturn::new(false);
        trigger_event(ConsoleTextEvent {
            command,
            parameters,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_rcon_login_attempt(&mut self, ip: String, password: String, success: bool) -> bool {
        let handled = EventReturn::new(false);
        trigger_event(RconLoginAttemptEvent {
            ip,
            password,
            success,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_tick(&mut self, elapsed: i32) {
        trigger_event(TickEvent { elapsed });
    }

    fn on_npc_finish_move(&mut self, npc: NPC) {
        trigger_event(NpcFinishMoveEvent { npc });
    }

    fn on_npc_create(&mut self, npc: NPC) {
        trigger_event(NpcCreateEvent { npc });
    }

    fn on_npc_destroy(&mut self, npc: NPC) {
        trigger_event(NpcDestroyEvent { npc });
    }

    fn on_npc_weapon_state_change(&mut self, npc: NPC, new_state: i32, old_state: i32) {
        trigger_event(NpcWeaponStateChangeEvent {
            npc,
            new_state,
            old_state,
        });
    }

    fn on_npc_take_damage(
        &mut self,
        npc: NPC,
        damager: Option<Player>,
        damage: f32,
        weapon: i32,
        body_part: BodyPart,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcTakeDamageEvent {
            npc,
            damager,
            damage,
            weapon,
            body_part,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_give_damage(
        &mut self,
        npc: NPC,
        damaged: Player,
        damage: f32,
        weapon: i32,
        body_part: BodyPart,
    ) -> bool {
        let handled = EventReturn::new(false);
        trigger_event(NpcGiveDamageEvent {
            npc,
            damaged,
            damage,
            weapon,
            body_part,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_death(&mut self, npc: NPC, killer: Option<Player>, reason: i32) {
        trigger_event(NpcDeathEvent {
            npc,
            killer,
            reason,
        });
    }

    fn on_npc_spawn(&mut self, npc: NPC) {
        trigger_event(NpcSpawnEvent { npc });
    }

    fn on_npc_respawn(&mut self, npc: NPC) {
        trigger_event(NpcRespawnEvent { npc });
    }

    fn on_npc_playback_start(&mut self, npc: NPC, record_id: i32) {
        trigger_event(NpcPlaybackStartEvent { npc, record_id });
    }

    fn on_npc_playback_end(&mut self, npc: NPC, record_id: i32) {
        trigger_event(NpcPlaybackEndEvent { npc, record_id });
    }

    fn on_npc_shot_missed(&mut self, npc: NPC, weapon: PlayerWeapon, offset: Vector3) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcShotMissedEvent {
            npc,
            weapon,
            offset,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_shot_player(
        &mut self,
        npc: NPC,
        player: Player,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcShotPlayerEvent {
            npc,
            player,
            weapon,
            offset,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_shot_npc(
        &mut self,
        npc: NPC,
        npc_target: NPC,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcShotNpcEvent {
            npc,
            npc_target,
            weapon,
            offset,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_shot_vehicle(
        &mut self,
        npc: NPC,
        vehicle: Vehicle,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcShotVehicleEvent {
            npc,
            vehicle,
            weapon,
            offset,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_shot_object(
        &mut self,
        npc: NPC,
        object: Object,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcShotObjectEvent {
            npc,
            object,
            weapon,
            offset,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_shot_player_object(
        &mut self,
        npc: NPC,
        object: PlayerObject,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcShotPlayerObjectEvent {
            npc,
            object,
            weapon,
            offset,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_finish_node_point(&mut self, npc: NPC, node_id: i32, point_id: i32) {
        trigger_event(NpcFinishNodePointEvent {
            npc,
            node_id,
            point_id,
        });
    }

    fn on_npc_finish_node(&mut self, npc: NPC, node_id: i32) {
        trigger_event(NpcFinishNodeEvent { npc, node_id });
    }

    fn on_npc_change_node(&mut self, npc: NPC, new_node_id: i32, old_node_id: i32) -> bool {
        let handled = EventReturn::new(true);
        trigger_event(NpcChangeNodeEvent {
            npc,
            new_node_id,
            old_node_id,
            handled: handled.clone(),
        });
        handled.get()
    }

    fn on_npc_finish_move_path(&mut self, npc: NPC, path_id: i32) {
        trigger_event(NpcFinishMovePathEvent { npc, path_id });
    }

    fn on_npc_finish_move_path_point(&mut self, npc: NPC, path_id: i32, point_id: i32) {
        trigger_event(NpcFinishMovePathPointEvent {
            npc,
            path_id,
            point_id,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::EventReturn;

    #[test]
    fn event_return_clone_shares_state() {
        let ret = EventReturn::new(true);
        let cloned = ret.clone();
        assert!(ret.get());
        cloned.set(false);
        assert!(!ret.get());
    }
}
