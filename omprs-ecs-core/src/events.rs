//! Central event dispatcher trait and C-API event registration helpers.
//!
//! Connects open.mp C-API callbacks to registered Rust modules implementing
//! the [`Events`] trait, covering player, vehicle, object, actor, dialog,
//! textdraw, gangzone, menu, checkpoint, pickup, and NPC events.

use crate::{
    actors::{
        Actor,
        events::{OMPRS_ECS_OnActorStreamIn, OMPRS_ECS_OnActorStreamOut, OMPRS_ECS_OnPlayerGiveDamageActor},
    },
    checkpoints::events::{
        OMPRS_ECS_OnPlayerEnterCheckpoint, OMPRS_ECS_OnPlayerEnterRaceCheckpoint,
        OMPRS_ECS_OnPlayerLeaveCheckpoint, OMPRS_ECS_OnPlayerLeaveRaceCheckpoint,
    },
    classes::events::OMPRS_ECS_OnPlayerRequestClass,
    core::events::{OMPRS_ECS_OnConsoleText, OMPRS_ECS_OnRconLoginAttempt, OMPRS_ECS_OnTick},
    gangzones::{
        GangZone,
        events::{
            OMPRS_ECS_OnPlayerClickGangZone, OMPRS_ECS_OnPlayerEnterGangZone, OMPRS_ECS_OnPlayerLeaveGangZone,
        },
    },
    menus::events::{OMPRS_ECS_OnPlayerExitedMenu, OMPRS_ECS_OnPlayerSelectedMenuRow},
    models::{
        ModelDownloadType,
        events::{OMPRS_ECS_OnPlayerFinishedDownloading, OMPRS_ECS_OnPlayerRequestDownload},
    },
    npc::{
        NPC,
        events::{
            OMPRS_ECS_OnNPCChangeNode, OMPRS_ECS_OnNPCCreate, OMPRS_ECS_OnNPCDeath, OMPRS_ECS_OnNPCDestroy,
            OMPRS_ECS_OnNPCFinishMove, OMPRS_ECS_OnNPCFinishMovePath, OMPRS_ECS_OnNPCFinishMovePathPoint,
            OMPRS_ECS_OnNPCFinishNode, OMPRS_ECS_OnNPCFinishNodePoint, OMPRS_ECS_OnNPCGiveDamage,
            OMPRS_ECS_OnNPCPlaybackEnd, OMPRS_ECS_OnNPCPlaybackStart, OMPRS_ECS_OnNPCRespawn,
            OMPRS_ECS_OnNPCShotMissed, OMPRS_ECS_OnNPCShotNPC, OMPRS_ECS_OnNPCShotObject,
            OMPRS_ECS_OnNPCShotPlayer, OMPRS_ECS_OnNPCShotPlayerObject, OMPRS_ECS_OnNPCShotVehicle,
            OMPRS_ECS_OnNPCSpawn, OMPRS_ECS_OnNPCTakeDamage, OMPRS_ECS_OnNPCWeaponStateChange,
        },
    },
    objects::{
        Object, ObjectAttachmentSlotData, ObjectEditResponse, PlayerObject,
        events::{
            OMPRS_ECS_OnObjectMove, OMPRS_ECS_OnPlayerEditAttachedObject, OMPRS_ECS_OnPlayerEditObject,
            OMPRS_ECS_OnPlayerEditPlayerObject, OMPRS_ECS_OnPlayerObjectMove, OMPRS_ECS_OnPlayerSelectObject,
            OMPRS_ECS_OnPlayerSelectPlayerObject,
        },
    },
    pickups::{Pickup, events::OMPRS_ECS_OnPlayerPickUpPickup},
    players::{
        BodyPart, Player, PlayerClickSource, PlayerState, PlayerWeapon,
        events::{
            OMPRS_ECS_OnClientCheckResponse,
            OMPRS_ECS_OnIncomingConnection,
            OMPRS_ECS_OnPlayerClickMap,
            OMPRS_ECS_OnPlayerClickPlayer,
            OMPRS_ECS_OnPlayerCommandText,
            OMPRS_ECS_OnPlayerConnect,
            OMPRS_ECS_OnPlayerDeath,
            OMPRS_ECS_OnPlayerDisconnect,
            OMPRS_ECS_OnPlayerGiveDamage,
            OMPRS_ECS_OnPlayerInteriorChange,
            OMPRS_ECS_OnPlayerKeyStateChange,
            OMPRS_ECS_OnPlayerRequestSpawn,
            OMPRS_ECS_OnPlayerShotMissed,
            OMPRS_ECS_OnPlayerShotObject,
            OMPRS_ECS_OnPlayerShotPlayer,
            OMPRS_ECS_OnPlayerShotPlayerObject,
            OMPRS_ECS_OnPlayerShotVehicle,
            OMPRS_ECS_OnPlayerSpawn,
            OMPRS_ECS_OnPlayerStateChange,
            OMPRS_ECS_OnPlayerStreamIn,
            OMPRS_ECS_OnPlayerStreamOut,
            OMPRS_ECS_OnPlayerTakeDamage,
            OMPRS_ECS_OnPlayerText,
            OMPRS_ECS_OnPlayerUpdate,
            // OMPRS_ECS_OnReceivePacket, OMPRS_ECS_OnReceiveRpc,
        },
    },
    scripting::dialogs::{DialogResponse, events::OMPRS_ECS_OnDialogResponse},
    textdraws::{
        PlayerTextDraw, TextDraw,
        events::{
            OMPRS_ECS_OnPlayerCancelPlayerTextDrawSelection, OMPRS_ECS_OnPlayerCancelTextDrawSelection,
            OMPRS_ECS_OnPlayerClickPlayerTextDraw, OMPRS_ECS_OnPlayerClickTextDraw,
        },
    },
    types::{network::PeerDisconnectReason, vector::Vector3},
    vehicles::{
        UnoccupiedVehicleUpdate, Vehicle,
        events::{
            OMPRS_ECS_OnEnterExitModShop, OMPRS_ECS_OnPlayerEnterVehicle, OMPRS_ECS_OnPlayerExitVehicle,
            OMPRS_ECS_OnTrailerUpdate, OMPRS_ECS_OnUnoccupiedVehicleUpdate,
            OMPRS_ECS_OnVehicleDamageStatusUpdate, OMPRS_ECS_OnVehicleDeath, OMPRS_ECS_OnVehicleMod,
            OMPRS_ECS_OnVehiclePaintJob, OMPRS_ECS_OnVehicleRespray, OMPRS_ECS_OnVehicleSirenStateChange,
            OMPRS_ECS_OnVehicleSpawn, OMPRS_ECS_OnVehicleStreamIn, OMPRS_ECS_OnVehicleStreamOut,
        },
    },
};

use std::ffi::{c_char, c_void};
use std::sync::OnceLock;

pub type EventAddHandlerFn =
    unsafe extern "C" fn(name: *const c_char, priority: i32, callback: *const c_void) -> bool;
pub type EventRemoveHandlerFn =
    unsafe extern "C" fn(name: *const c_char, priority: i32, callback: *const c_void) -> bool;
pub type EventRemoveAllHandlersFn =
    unsafe extern "C" fn(name: *const c_char, priority: i32) -> bool;

/// Resolved `Event_AddHandler` C-API function pointer stored in a `OnceLock`.
pub static OMPRS_ECS_Event_AddHandler: OnceLock<EventAddHandlerFn> = OnceLock::new();
/// Resolved `Event_RemoveHandler` C-API function pointer.
pub static OMPRS_ECS_Event_RemoveHandler: OnceLock<EventRemoveHandlerFn> = OnceLock::new();
/// Resolved `Event_RemoveAllHandlers` C-API function pointer.
pub static OMPRS_ECS_Event_RemoveAllHandlers: OnceLock<EventRemoveAllHandlersFn> = OnceLock::new();

/// Dynamically unregisters a previously added event handler via open.mp C-API.
pub fn remove_event_handler(name: &str, priority: i32, callback: *const c_void) -> bool {
    let Ok(cname) = std::ffi::CString::new(name) else {
        log::error!("remove_event_handler: invalid event name '{name}'");
        return false;
    };
    let Some(func) = OMPRS_ECS_Event_RemoveHandler.get() else {
        log::error!("remove_event_handler: Event_RemoveHandler not initialized");
        return false;
    };
    // SAFETY: `cname` is a valid NUL-terminated string; caller guarantees `callback` matches the registered handler.
    unsafe { func(cname.as_ptr(), priority, callback) }
}

/// Unregisters all event handlers matching the given event name and priority.
pub fn remove_all_event_handlers(name: &str, priority: i32) -> bool {
    let Ok(cname) = std::ffi::CString::new(name) else {
        log::error!("remove_all_event_handlers: invalid event name '{name}'");
        return false;
    };
    let Some(func) = OMPRS_ECS_Event_RemoveAllHandlers.get() else {
        log::error!("remove_all_event_handlers: Event_RemoveAllHandlers not initialized");
        return false;
    };
    // SAFETY: `cname` is a valid NUL-terminated string.
    unsafe { func(cname.as_ptr(), priority) }
}

#[repr(C)]
pub struct EventArgs<T> {
    pub size: u8,
    pub list: *const T,
}

/// Safe fallback value trait for types read via `EventArgs::value`.
/// Used instead of `std::mem::zeroed()` to avoid UB when encountering null pointers.
pub trait EventArgDefault: Copy {
    fn default_value() -> Self;
}

impl<T> EventArgDefault for *const T {
    #[inline(always)]
    fn default_value() -> Self {
        std::ptr::null()
    }
}

impl<T> EventArgDefault for *mut T {
    #[inline(always)]
    fn default_value() -> Self {
        std::ptr::null_mut()
    }
}

macro_rules! impl_event_arg_default {
    ($($t:ty),* $(,)?) => {
        $(
            impl EventArgDefault for $t {
                #[inline(always)]
                fn default_value() -> Self {
                    Default::default()
                }
            }
        )*
    };
}

impl_event_arg_default!(
    bool,
    i8,
    i16,
    i32,
    i64,
    isize,
    u8,
    u16,
    u32,
    u64,
    usize,
    f32,
    f64,
    crate::types::stringview::StringView,
);

impl<T> EventArgs<T> {
    /// Reads a typed argument value from an open.mp event payload safely.
    /// Replaces verbose nested raw-pointer dereference chains across event callbacks.
    ///
    /// # Safety
    /// Although `size == 0` and null pointers return `EventArgDefault::event_arg_default()`,
    /// callers must ensure closure `f` extracts a valid field matching the layout of `T`
    /// and that any non-null pointer references an initialized value.
    #[inline(always)]
    pub unsafe fn value<U: EventArgDefault>(&self, f: impl FnOnce(&T) -> *const U) -> U {
        // SAFETY: Caller guarantees `self.list` is valid when non-null and `self.size > 0`,
        // and that any non-null field pointer returned by `f` is properly aligned and initialized.
        unsafe {
            if self.size == 0 || self.list.is_null() {
                return U::default_value();
            }
            let val_ptr = f(&*self.list);
            if val_ptr.is_null() {
                return U::default_value();
            }
            *val_ptr
        }
    }
}

pub fn load_event_functions() {
    let address = crate::helper::get_module_symbol_address("$CAPI", "Event_AddHandler")
        .expect("could not find 'Event_AddHandler' address");
    let func: EventAddHandlerFn = unsafe { std::mem::transmute(address) };
    let _ = OMPRS_ECS_Event_AddHandler.set(func);

    if let Some(rm_addr) = crate::helper::get_module_symbol_address("$CAPI", "Event_RemoveHandler") {
        let rm_func: EventRemoveHandlerFn = unsafe { std::mem::transmute(rm_addr) };
        let _ = OMPRS_ECS_Event_RemoveHandler.set(rm_func);
    }
    if let Some(rm_all_addr) =
        crate::helper::get_module_symbol_address("$CAPI", "Event_RemoveAllHandlers")
    {
        let rm_all_func: EventRemoveAllHandlersFn = unsafe { std::mem::transmute(rm_all_addr) };
        let _ = OMPRS_ECS_Event_RemoveAllHandlers.set(rm_all_func);
    }

    unsafe {
        add_handler!(onPlayerGiveDamageActor);
        add_handler!(onActorStreamIn);
        add_handler!(onActorStreamOut);
        add_handler!(onPlayerEnterCheckpoint);
        add_handler!(onPlayerLeaveCheckpoint);
        add_handler!(onPlayerEnterRaceCheckpoint);
        add_handler!(onPlayerLeaveRaceCheckpoint);
        add_handler!(onPlayerRequestClass);
        add_handler!(onRconLoginAttempt);
        add_handler!(onTick);
        add_handler!(onPlayerFinishedDownloading);
        add_handler!(onPlayerRequestDownload);
        add_handler!(onDialogResponse);
        add_handler!(onPlayerEnterGangZone);
        add_handler!(onPlayerLeaveGangZone);
        add_handler!(onPlayerClickGangZone);
        add_handler!(onPlayerSelectedMenuRow);
        add_handler!(onPlayerExitedMenu);
        add_handler!(onObjectMove);
        add_handler!(onPlayerObjectMove);
        add_handler!(onPlayerEditObject);
        add_handler!(onPlayerEditAttachedObject);
        add_handler!(onPlayerSelectObject);
        add_handler!(onPlayerPickUpPickup);
        add_handler!(onPlayerCancelTextDrawSelection);
        add_handler!(onPlayerCancelPlayerTextDrawSelection);
        add_handler!(onPlayerClickTextDraw);
        add_handler!(onPlayerClickPlayerTextDraw);
        add_handler!(onPlayerConnect);
        add_handler!(onPlayerSpawn);
        add_handler!(onPlayerCommandText);
        add_handler!(onPlayerKeyStateChange);
        add_handler!(onIncomingConnection);
        add_handler!(onPlayerDisconnect);
        add_handler!(onPlayerRequestSpawn);
        add_handler!(onPlayerStreamIn);
        add_handler!(onPlayerStreamOut);
        add_handler!(onPlayerText);
        add_handler!(onPlayerShotMissed);
        add_handler!(onPlayerShotPlayer);
        add_handler!(onPlayerShotVehicle);
        add_handler!(onPlayerShotObject);
        add_handler!(onPlayerShotPlayerObject);
        add_handler!(onPlayerDeath);
        add_handler!(onPlayerTakeDamage);
        add_handler!(onPlayerGiveDamage);
        add_handler!(onPlayerInteriorChange);
        add_handler!(onPlayerStateChange);
        add_handler!(onPlayerClickMap);
        add_handler!(onPlayerClickPlayer);
        add_handler!(onClientCheckResponse);
        add_handler!(onPlayerUpdate);
        add_handler!(onVehicleStreamIn);
        add_handler!(onVehicleStreamOut);
        add_handler!(onVehicleDeath);
        add_handler!(onPlayerEnterVehicle);
        add_handler!(onPlayerExitVehicle);
        add_handler!(onVehicleDamageStatusUpdate);
        add_handler!(onVehiclePaintJob);
        add_handler!(onVehicleMod);
        add_handler!(onVehicleRespray);
        add_handler!(onEnterExitModShop);
        add_handler!(onVehicleSpawn);
        add_handler!(onUnoccupiedVehicleUpdate);
        add_handler!(onTrailerUpdate);
        add_handler!(onVehicleSirenStateChange);
        add_handler!(onConsoleText);
        add_handler!(onPlayerEditPlayerObject);
        add_handler!(onPlayerSelectPlayerObject);
        add_handler!(onNPCFinishMove, OMPRS_ECS_OnNPCFinishMove);
        add_handler!(onNPCCreate, OMPRS_ECS_OnNPCCreate);
        add_handler!(onNPCDestroy, OMPRS_ECS_OnNPCDestroy);
        add_handler!(onNPCWeaponStateChange, OMPRS_ECS_OnNPCWeaponStateChange);
        add_handler!(onNPCTakeDamage, OMPRS_ECS_OnNPCTakeDamage);
        add_handler!(onNPCGiveDamage, OMPRS_ECS_OnNPCGiveDamage);
        add_handler!(onNPCDeath, OMPRS_ECS_OnNPCDeath);
        add_handler!(onNPCSpawn, OMPRS_ECS_OnNPCSpawn);
        add_handler!(onNPCRespawn, OMPRS_ECS_OnNPCRespawn);
        add_handler!(onNPCPlaybackStart, OMPRS_ECS_OnNPCPlaybackStart);
        add_handler!(onNPCPlaybackEnd, OMPRS_ECS_OnNPCPlaybackEnd);
        add_handler!(onNPCShotMissed, OMPRS_ECS_OnNPCShotMissed);
        add_handler!(onNPCShotPlayer, OMPRS_ECS_OnNPCShotPlayer);
        add_handler!(onNPCShotNPC, OMPRS_ECS_OnNPCShotNPC);
        add_handler!(onNPCShotVehicle, OMPRS_ECS_OnNPCShotVehicle);
        add_handler!(onNPCShotObject, OMPRS_ECS_OnNPCShotObject);
        add_handler!(onNPCShotPlayerObject, OMPRS_ECS_OnNPCShotPlayerObject);
        add_handler!(onNPCFinishNodePoint, OMPRS_ECS_OnNPCFinishNodePoint);
        add_handler!(onNPCFinishNode, OMPRS_ECS_OnNPCFinishNode);
        add_handler!(onNPCChangeNode, OMPRS_ECS_OnNPCChangeNode);
        add_handler!(onNPCFinishMovePath, OMPRS_ECS_OnNPCFinishMovePath);
        add_handler!(onNPCFinishMovePathPoint, OMPRS_ECS_OnNPCFinishMovePathPoint);
    }
}

#[allow(unused_variables)]
pub trait Events {
    /// Called when a player clicks Spawn or presses SHIFT in class selection.
    fn on_player_request_spawn(&mut self, player: Player) -> bool {
        true
    }

    /// Called when a player spawns into the world.
    fn on_player_spawn(&mut self, player: Player) {}

    /// Called when a client opens a network connection with the server.
    fn on_incoming_connection(&mut self, player: Player, ip_address: String, port: i32) {}

    /// Called when a player completes connection (`OnPlayerConnect`).
    fn on_player_connect(&mut self, player: Player) {}

    /// Called when a player disconnects from the server.
    fn on_player_disconnect(&mut self, player: Player, reason: PeerDisconnectReason) {}

    /// Called when a player streams in for another player.
    fn on_player_stream_in(&mut self, player: Player, for_player: Player) {}

    /// Called when a player streams out for another player.
    fn on_player_stream_out(&mut self, player: Player, for_player: Player) {}

    /// Called when a player sends a regular chat message.
    fn on_player_text(&mut self, player: Player, message: String) -> bool {
        true
    }

    /// Called when a player enters a `/command` in chat.
    fn on_player_command_text(&mut self, player: Player, message: String) -> bool {
        false
    }

    /// Called when an incoming network packet is received.
    fn on_receive_packet(
        &mut self,
        player: Player,
        id: i32,
        data_ptr: *mut u8,
        data_len: i32,
    ) -> bool {
        true
    }

    /// Called when an incoming network RPC is received.
    fn on_receive_rpc(
        &mut self,
        player: Player,
        id: i32,
        data_ptr: *mut u8,
        data_len: i32,
    ) -> bool {
        true
    }

    fn on_player_shot_missed(
        &mut self,
        player: Player,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// Called when a player shoots another player.
    fn on_player_shot_player(
        &mut self,
        player: Player,
        target: Player,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// Called when a player shoots a vehicle.
    fn on_player_shot_vehicle(
        &mut self,
        player: Player,
        target: Vehicle,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// Called when a player shoots a global object.
    fn on_player_shot_object(
        &mut self,
        player: Player,
        target: Object,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// Called when a player shoots a per-player object.
    fn on_player_shot_player_object(
        &mut self,
        player: Player,
        target: PlayerObject,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// Called when a player's score changes.
    fn on_player_score_change(&mut self, player: Player, score: i32) {}

    /// Called when a player's name changes.
    fn on_player_name_change(&mut self, player: Player, old_name: String) {}

    /// Called when a player changes interior.
    fn on_player_interior_change(&mut self, player: Player, new_interior: i32, old_interior: i32) {}

    /// Called when a player's state changes (e.g. on-foot to driver).
    fn on_player_state_change(
        &mut self,
        player: Player,
        new_state: PlayerState,
        old_state: PlayerState,
    ) {
    }

    /// Called when a player presses or releases tracked keys.
    fn on_player_key_state_change(&mut self, player: Player, new_keys: i32, old_keys: i32) {}

    /// Called when a player dies.
    fn on_player_death(&mut self, player: Player, killer: Option<Player>, reason: i32) {}

    /// Called when a player takes damage.
    fn on_player_take_damage(
        &mut self,
        player: Player,
        from: Option<Player>,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
    }

    /// Called when a player deals damage to another player.
    fn on_player_give_damage(
        &mut self,
        player: Player,
        to: Player,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
    }

    /// Called when a player places a waypoint marker on the pause menu map.
    fn on_player_click_map(&mut self, player: Player, pos: Vector3) {}

    /// Called when a player double-clicks another player on the scoreboard.
    fn on_player_click_player(
        &mut self,
        player: Player,
        clicked: Player,
        source: PlayerClickSource,
    ) {
    }

    /// Called when a client responds to a `send_client_check` memory/anti-cheat query.
    fn on_client_check_response(
        &mut self,
        player: Player,
        action_type: i32,
        address: i32,
        results: i32,
    ) {
    }

    /// Called frequently whenever a player sends a state update packet to the server.
    /// Useful for anti-cheat checks on health, armour, or weapon switching.
    fn on_player_update(&mut self, player: Player) -> bool {
        true
    }

    /// Called when a player finishes downloading custom models.
    fn on_player_finished_downloading(&mut self, player: Player) {}

    /// Called when a player requests to download a custom model.
    fn on_player_request_download(
        &mut self,
        player: Player,
        model_type: ModelDownloadType,
        checksum: i32,
    ) -> bool {
        true
    }

    /// Called when a player deals damage to an actor.
    fn on_player_give_damage_actor(
        &mut self,
        player: Player,
        actor: Actor,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
    }

    /// Called when an actor streams in for a player.
    fn on_actor_stream_in(&mut self, actor: Actor, player: Player) {}

    /// Called when an actor streams out for a player.
    fn on_actor_stream_out(&mut self, actor: Actor, player: Player) {}

    /// Called when a player enters their checkpoint.
    fn on_player_enter_checkpoint(&mut self, player: Player) {}

    /// Called when a player leaves their checkpoint.
    fn on_player_leave_checkpoint(&mut self, player: Player) {}

    /// Called when a player enters their race checkpoint.
    fn on_player_enter_race_checkpoint(&mut self, player: Player) {}

    /// Called when a player leaves their race checkpoint.
    fn on_player_leave_race_checkpoint(&mut self, player: Player) {}

    /// Called when a player selects a class on the spawn screen.
    fn on_player_request_class(&mut self, player: Player, class_id: i32) -> bool {
        true
    }

    /// Called when a player responds to a dialog.
    fn on_dialog_response(
        &mut self,
        player: Player,
        dialog_id: i32,
        response: DialogResponse,
        list_item: i32,
        input_text: String,
    ) {
    }

    /// Called when a player enters a gangzone.
    /// Note: requires `use_check` to be enabled on the gangzone.
    fn on_player_enter_gang_zone(&mut self, player: Player, zone: GangZone) {}

    /// Called when a player leaves a gangzone.
    /// Note: requires `use_check` to be enabled on the gangzone.
    fn on_player_leave_gang_zone(&mut self, player: Player, zone: GangZone) {}

    /// Called when a player clicks a gangzone on the map.
    fn on_player_click_gang_zone(&mut self, player: Player, zone: GangZone) {}

    /// Called when a player selects an item from a classic menu.
    fn on_player_selected_menu_row(&mut self, player: Player, row: i32) {}

    /// Called when a player exits a classic menu.
    fn on_player_exited_menu(&mut self, player: Player) {}

    /// Called when a global object finishes moving.
    fn on_object_moved(&mut self, object: Object) {}

    /// Called when a per-player object finishes moving.
    fn on_player_object_moved(&mut self, player: Player, object: PlayerObject) {}

    /// Called when a player edits a global object.
    fn on_player_edit_object(
        &mut self,
        player: Player,
        object: Object,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
    }

    /// Called when a player edits a per-player object.
    fn on_player_object_edited(
        &mut self,
        player: Player,
        object: PlayerObject,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
    }

    /// Called when a player finishes editing an attached object.
    fn on_player_edit_attached_object(
        &mut self,
        player: Player,
        index: i32,
        saved: bool,
        data: ObjectAttachmentSlotData,
    ) {
    }

    /// Called when a player selects a global object.
    fn on_player_select_object(
        &mut self,
        player: Player,
        object: Object,
        model: i32,
        position: Vector3,
    ) {
    }

    /// Called when a player selects a per-player object.
    fn on_player_object_selected(
        &mut self,
        player: Player,
        object: PlayerObject,
        model: i32,
        position: Vector3,
    ) {
    }

    /// Called when a player picks up a pickup.
    fn on_player_pick_up_pickup(&mut self, player: Player, pickup: Pickup) {}

    /// Called when a player cancels global textdraw selection.
    fn on_player_cancel_text_draw_selection(&mut self, player: Player) -> bool {
        true
    }

    /// Called when a player cancels per-player textdraw selection.
    fn on_player_cancel_player_text_draw_selection(&mut self, player: Player) -> bool {
        true
    }

    /// Called when a player clicks a global textdraw.
    fn on_player_click_text_draw(&mut self, player: Player, textdraw: TextDraw) {}

    /// Called when a player clicks a per-player textdraw.
    fn on_player_click_player_text_draw(&mut self, player: Player, textdraw: PlayerTextDraw) {}

    /// Called when a vehicle streams in for a player.
    fn on_vehicle_stream_in(&mut self, vehicle: Vehicle, player: Player) {}

    /// Called when a vehicle streams out for a player.
    fn on_vehicle_stream_out(&mut self, vehicle: Vehicle, player: Player) {}

    /// Called when a vehicle is destroyed (exploded or submerged).
    fn on_vehicle_death(&mut self, vehicle: Vehicle, player: Player) {}

    /// Called when a player starts entering a vehicle.
    fn on_player_enter_vehicle(&mut self, player: Player, vehicle: Vehicle, passenger: bool) {}

    /// Called when a player exits a vehicle.
    fn on_player_exit_vehicle(&mut self, player: Player, vehicle: Vehicle) {}

    /// Called when a vehicle's visual damage status changes.
    fn on_vehicle_damage_status_update(&mut self, vehicle: Vehicle, player: Player) {}

    /// Called when a vehicle's paintjob is changed in a mod shop.
    fn on_vehicle_paint_job(&mut self, player: Player, vehicle: Vehicle, paintjob: i32) -> bool {
        true
    }

    /// Called when a vehicle component is modified in a mod shop.
    fn on_vehicle_mod(&mut self, player: Player, vehicle: Vehicle, component: i32) -> bool {
        true
    }

    /// Called when a vehicle's colours are changed in a mod shop.
    fn on_vehicle_respray(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        colour1: i32,
        colour2: i32,
    ) -> bool {
        true
    }

    /// Called when a player enters or exits a mod shop.
    fn on_enter_exit_mod_shop(&mut self, player: Player, enterexit: bool, interior_id: i32) {}

    /// Called when a vehicle respawns.
    fn on_vehicle_spawn(&mut self, vehicle: Vehicle) {}

    /// Called when an unoccupied vehicle's position syncs.
    fn on_unoccupied_vehicle_update(
        &mut self,
        vehicle: Vehicle,
        player: Player,
        update_data: UnoccupiedVehicleUpdate,
    ) -> bool {
        true
    }

    /// Called when a trailer's position updates.
    fn on_trailer_update(&mut self, player: Player, vehicle: Vehicle) -> bool {
        true
    }

    /// Called when a vehicle's siren state changes.
    fn on_vehicle_siren_state_change(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        sirenstate: i32,
    ) -> bool {
        true
    }

    /// Called when a command is entered in the server console (`badret = true`).
    fn on_console_text(&mut self, command: String, parameters: String) -> bool {
        false
    }

    /// Called when an RCON command is submitted.
    fn on_rcon_command(&mut self, cmd: String) -> bool {
        true
    }

    /// Called on every RCON login attempt.
    fn on_rcon_login_attempt(&mut self, ip: String, password: String, success: bool) -> bool {
        true
    }

    fn on_tick(&mut self, elapsed: i32) {}

    fn on_npc_finish_move(&mut self, npc: NPC) {}
    fn on_npc_create(&mut self, npc: NPC) {}
    fn on_npc_destroy(&mut self, npc: NPC) {}
    fn on_npc_weapon_state_change(&mut self, npc: NPC, new_state: i32, old_state: i32) {}
    fn on_npc_take_damage(
        &mut self,
        npc: NPC,
        damager: Option<Player>,
        damage: f32,
        weapon: i32,
        body_part: BodyPart,
    ) -> bool {
        true
    }
    fn on_npc_give_damage(
        &mut self,
        npc: NPC,
        damaged: Player,
        damage: f32,
        weapon: i32,
        body_part: BodyPart,
    ) -> bool {
        false
    }
    fn on_npc_death(&mut self, npc: NPC, killer: Option<Player>, reason: i32) {}
    fn on_npc_spawn(&mut self, npc: NPC) {}
    fn on_npc_respawn(&mut self, npc: NPC) {}
    fn on_npc_playback_start(&mut self, npc: NPC, record_id: i32) {}
    fn on_npc_playback_end(&mut self, npc: NPC, record_id: i32) {}
    fn on_npc_shot_missed(&mut self, npc: NPC, weapon: PlayerWeapon, offset: Vector3) -> bool {
        true
    }
    fn on_npc_shot_player(
        &mut self,
        npc: NPC,
        player: Player,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        true
    }
    fn on_npc_shot_npc(
        &mut self,
        npc: NPC,
        npc_target: NPC,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        true
    }
    fn on_npc_shot_vehicle(
        &mut self,
        npc: NPC,
        vehicle: Vehicle,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        true
    }
    fn on_npc_shot_object(
        &mut self,
        npc: NPC,
        object: Object,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        true
    }
    fn on_npc_shot_player_object(
        &mut self,
        npc: NPC,
        object: PlayerObject,
        weapon: PlayerWeapon,
        offset: Vector3,
    ) -> bool {
        true
    }
    fn on_npc_finish_node_point(&mut self, npc: NPC, node_id: i32, point_id: i32) {}
    fn on_npc_finish_node(&mut self, npc: NPC, node_id: i32) {}
    fn on_npc_change_node(&mut self, npc: NPC, new_node_id: i32, old_node_id: i32) -> bool {
        true
    }
    fn on_npc_finish_move_path(&mut self, npc: NPC, path_id: i32) {}
    fn on_npc_finish_move_path_point(&mut self, npc: NPC, path_id: i32, point_id: i32) {}
}

#[cfg(test)]
mod tests {
    use super::EventArgs;
    use crate::types::stringview::StringView;
    use std::ffi::c_void;

    #[repr(C)]
    struct DummyArgs {
        id: *const i32,
        ptr: *const *const c_void,
        text: *const StringView,
    }

    #[test]
    fn event_args_handles_zero_size_and_nulls_safely() {
        let empty = EventArgs::<DummyArgs> {
            size: 0,
            list: std::ptr::null(),
        };
        assert_eq!(unsafe { empty.value(|a| a.id) }, 0);
        assert!(unsafe { empty.value(|a| a.ptr) }.is_null());
        assert_eq!(unsafe { empty.value(|a| a.text) }.get_data(), "");

        let null_fields = DummyArgs {
            id: std::ptr::null(),
            ptr: std::ptr::null(),
            text: std::ptr::null(),
        };
        let args = EventArgs {
            size: 3,
            list: &null_fields,
        };
        assert_eq!(unsafe { args.value(|a| a.id) }, 0);
        assert!(unsafe { args.value(|a| a.ptr) }.is_null());
        assert_eq!(unsafe { args.value(|a| a.text) }.get_data(), "");
    }

    #[test]
    fn event_args_reads_valid_field() {
        let val = 123_i32;
        let inner = DummyArgs {
            id: &val,
            ptr: std::ptr::null(),
            text: std::ptr::null(),
        };
        let args = EventArgs {
            size: 3,
            list: &inner,
        };
        assert_eq!(unsafe { args.value(|a| a.id) }, 123);
    }
}
