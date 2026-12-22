//! การบริหารจัดการอีเวนต์และการรับส่งข้อมูลโต้ตอบ (Event Handling)
//!
//! โมดูลนี้ทำหน้าที่เป็นศูนย์กลางเชื่อมโยง (Hub) ให้กับ Callback ทั้งหมด
//! ที่ส่งมาจากตัวเกม C++ เพื่อให้ฝั่ง Rust สามารถรับรู้และประมวลผลตามเหตุการณ์
//! (เช่น ผู้เล่นเชื่อมต่อเข้าเซิร์ฟเวอร์, พิมพ์ข้อความแชท, ยิงปืนโดนสิ่งของ ฯลฯ)

use crate::{
    actors::{
        Actor,
        events::{OMPRS_OnActorStreamIn, OMPRS_OnActorStreamOut, OMPRS_OnPlayerGiveDamageActor},
    },
    checkpoints::events::{
        OMPRS_OnPlayerEnterCheckpoint, OMPRS_OnPlayerEnterRaceCheckpoint,
        OMPRS_OnPlayerLeaveCheckpoint, OMPRS_OnPlayerLeaveRaceCheckpoint,
    },
    classes::events::OMPRS_OnPlayerRequestClass,
    core::events::{OMPRS_OnConsoleText, OMPRS_OnRconLoginAttempt, OMPRS_OnTick},
    gangzones::{
        GangZone,
        events::{
            OMPRS_OnPlayerClickGangZone, OMPRS_OnPlayerEnterGangZone, OMPRS_OnPlayerLeaveGangZone,
        },
    },
    menus::events::{OMPRS_OnPlayerExitedMenu, OMPRS_OnPlayerSelectedMenuRow},
    models::{
        ModelDownloadType,
        events::{OMPRS_OnPlayerFinishedDownloading, OMPRS_OnPlayerRequestDownload},
    },
    npc::{
        NPC,
        events::{
            OMPRS_OnNPCChangeNode, OMPRS_OnNPCCreate, OMPRS_OnNPCDeath, OMPRS_OnNPCDestroy,
            OMPRS_OnNPCFinishMove, OMPRS_OnNPCFinishMovePath, OMPRS_OnNPCFinishMovePathPoint,
            OMPRS_OnNPCFinishNode, OMPRS_OnNPCFinishNodePoint, OMPRS_OnNPCGiveDamage,
            OMPRS_OnNPCPlaybackEnd, OMPRS_OnNPCPlaybackStart, OMPRS_OnNPCRespawn,
            OMPRS_OnNPCShotMissed, OMPRS_OnNPCShotNPC, OMPRS_OnNPCShotObject,
            OMPRS_OnNPCShotPlayer, OMPRS_OnNPCShotPlayerObject, OMPRS_OnNPCShotVehicle,
            OMPRS_OnNPCSpawn, OMPRS_OnNPCTakeDamage, OMPRS_OnNPCWeaponStateChange,
        },
    },
    objects::{
        Object, ObjectAttachmentSlotData, ObjectEditResponse, PlayerObject,
        events::{
            OMPRS_OnObjectMove, OMPRS_OnPlayerEditAttachedObject, OMPRS_OnPlayerEditObject,
            OMPRS_OnPlayerEditPlayerObject, OMPRS_OnPlayerObjectMove, OMPRS_OnPlayerSelectObject,
            OMPRS_OnPlayerSelectPlayerObject,
        },
    },
    pickups::{Pickup, events::OMPRS_OnPlayerPickUpPickup},
    players::{
        BodyPart, Player, PlayerClickSource, PlayerState, PlayerWeapon,
        events::{
            OMPRS_OnClientCheckResponse,
            OMPRS_OnIncomingConnection,
            OMPRS_OnPlayerClickMap,
            OMPRS_OnPlayerClickPlayer,
            OMPRS_OnPlayerCommandText,
            OMPRS_OnPlayerConnect,
            OMPRS_OnPlayerDeath,
            OMPRS_OnPlayerDisconnect,
            OMPRS_OnPlayerGiveDamage,
            OMPRS_OnPlayerInteriorChange,
            OMPRS_OnPlayerKeyStateChange,
            OMPRS_OnPlayerRequestSpawn,
            OMPRS_OnPlayerShotMissed,
            OMPRS_OnPlayerShotObject,
            OMPRS_OnPlayerShotPlayer,
            OMPRS_OnPlayerShotPlayerObject,
            OMPRS_OnPlayerShotVehicle,
            OMPRS_OnPlayerSpawn,
            OMPRS_OnPlayerStateChange,
            OMPRS_OnPlayerStreamIn,
            OMPRS_OnPlayerStreamOut,
            OMPRS_OnPlayerTakeDamage,
            OMPRS_OnPlayerText,
            OMPRS_OnPlayerUpdate,
            // OMPRS_OnReceivePacket, OMPRS_OnReceiveRpc,
        },
    },
    scripting::dialogs::{DialogResponse, events::OMPRS_OnDialogResponse},
    textdraws::{
        PlayerTextDraw, TextDraw,
        events::{
            OMPRS_OnPlayerCancelPlayerTextDrawSelection, OMPRS_OnPlayerCancelTextDrawSelection,
            OMPRS_OnPlayerClickPlayerTextDraw, OMPRS_OnPlayerClickTextDraw,
        },
    },
    types::{network::PeerDisconnectReason, vector::Vector3},
    vehicles::{
        UnoccupiedVehicleUpdate, Vehicle,
        events::{
            OMPRS_OnEnterExitModShop, OMPRS_OnPlayerEnterVehicle, OMPRS_OnPlayerExitVehicle,
            OMPRS_OnTrailerUpdate, OMPRS_OnUnoccupiedVehicleUpdate,
            OMPRS_OnVehicleDamageStatusUpdate, OMPRS_OnVehicleDeath, OMPRS_OnVehicleMod,
            OMPRS_OnVehiclePaintJob, OMPRS_OnVehicleRespray, OMPRS_OnVehicleSirenStateChange,
            OMPRS_OnVehicleSpawn, OMPRS_OnVehicleStreamIn, OMPRS_OnVehicleStreamOut,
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

/// ฟังก์ชัน Event_AddHandler ที่โหลดมาจาก C-API ใช้ OnceLock เพื่อไม่ให้เกิด data race
pub static OMPRS_Event_AddHandler: OnceLock<EventAddHandlerFn> = OnceLock::new();
/// ฟังก์ชัน Event_RemoveHandler ที่โหลดมาจาก C-API
pub static OMPRS_Event_RemoveHandler: OnceLock<EventRemoveHandlerFn> = OnceLock::new();
/// ฟังก์ชัน Event_RemoveAllHandlers ที่โหลดมาจาก C-API
pub static OMPRS_Event_RemoveAllHandlers: OnceLock<EventRemoveAllHandlersFn> = OnceLock::new();

/// ถอด event handler ที่ลงทะเบียนไว้แบบ dynamic ผ่าน open.mp C-API
pub fn remove_event_handler(name: &str, priority: i32, callback: *const c_void) -> bool {
    let Ok(cname) = std::ffi::CString::new(name) else {
        log::error!("remove_event_handler: invalid event name '{name}'");
        return false;
    };
    let Some(func) = OMPRS_Event_RemoveHandler.get() else {
        log::error!("remove_event_handler: Event_RemoveHandler not initialized");
        return false;
    };
    // SAFETY: `cname` is a valid NUL-terminated string; caller guarantees `callback` matches the registered handler.
    unsafe { func(cname.as_ptr(), priority, callback) }
}

/// ถอด event handler ทั้งหมดของชื่อ event และ priority ที่ระบุผ่าน open.mp C-API
pub fn remove_all_event_handlers(name: &str, priority: i32) -> bool {
    let Ok(cname) = std::ffi::CString::new(name) else {
        log::error!("remove_all_event_handlers: invalid event name '{name}'");
        return false;
    };
    let Some(func) = OMPRS_Event_RemoveAllHandlers.get() else {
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

/// ค่าเริ่มต้นที่ปลอดภัยสำหรับชนิดข้อมูลที่อ่านผ่าน `EventArgs::value`
/// ใช้แทน `std::mem::zeroed()` เพื่อป้องกัน Undefined Behavior เมื่อพบ null pointer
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
    /// ฟังก์ชันตัวช่วยดึงค่าจากรายการอาร์กิวเมนต์ของอีเวนต์ (Event Arguments) ได้อย่างปลอดภัย
    /// ช่วยลดการอ้างอิงและดึงค่า Pointer ซ้อนกันหลายชั้น (deep raw pointer dereferencing chains) ที่เคยใช้แบบเดิม
    ///
    /// # Safety
    /// แม้โค้ดภายในจะกรอง `size == 0` และ Null Pointer กลับเป็นค่าเริ่มต้นที่ปลอดภัยแล้ว
    /// แต่ Caller ยังคงต้องรับผิดชอบให้แน่ใจว่า Closure `f` ที่ส่งเข้ามาสกัดค่าใน memory map ได้ถูกต้อง
    /// และ pointer ที่ไม่เป็น null ชี้ไปยังค่าที่ initialized แล้วตาม layout ของ `T`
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
    let _ = OMPRS_Event_AddHandler.set(func);

    if let Some(rm_addr) = crate::helper::get_module_symbol_address("$CAPI", "Event_RemoveHandler") {
        let rm_func: EventRemoveHandlerFn = unsafe { std::mem::transmute(rm_addr) };
        let _ = OMPRS_Event_RemoveHandler.set(rm_func);
    }
    if let Some(rm_all_addr) =
        crate::helper::get_module_symbol_address("$CAPI", "Event_RemoveAllHandlers")
    {
        let rm_all_func: EventRemoveAllHandlersFn = unsafe { std::mem::transmute(rm_all_addr) };
        let _ = OMPRS_Event_RemoveAllHandlers.set(rm_all_func);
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
        add_handler!(onNPCFinishMove, OMPRS_OnNPCFinishMove);
        add_handler!(onNPCCreate, OMPRS_OnNPCCreate);
        add_handler!(onNPCDestroy, OMPRS_OnNPCDestroy);
        add_handler!(onNPCWeaponStateChange, OMPRS_OnNPCWeaponStateChange);
        add_handler!(onNPCTakeDamage, OMPRS_OnNPCTakeDamage);
        add_handler!(onNPCGiveDamage, OMPRS_OnNPCGiveDamage);
        add_handler!(onNPCDeath, OMPRS_OnNPCDeath);
        add_handler!(onNPCSpawn, OMPRS_OnNPCSpawn);
        add_handler!(onNPCRespawn, OMPRS_OnNPCRespawn);
        add_handler!(onNPCPlaybackStart, OMPRS_OnNPCPlaybackStart);
        add_handler!(onNPCPlaybackEnd, OMPRS_OnNPCPlaybackEnd);
        add_handler!(onNPCShotMissed, OMPRS_OnNPCShotMissed);
        add_handler!(onNPCShotPlayer, OMPRS_OnNPCShotPlayer);
        add_handler!(onNPCShotNPC, OMPRS_OnNPCShotNPC);
        add_handler!(onNPCShotVehicle, OMPRS_OnNPCShotVehicle);
        add_handler!(onNPCShotObject, OMPRS_OnNPCShotObject);
        add_handler!(onNPCShotPlayerObject, OMPRS_OnNPCShotPlayerObject);
        add_handler!(onNPCFinishNodePoint, OMPRS_OnNPCFinishNodePoint);
        add_handler!(onNPCFinishNode, OMPRS_OnNPCFinishNode);
        add_handler!(onNPCChangeNode, OMPRS_OnNPCChangeNode);
        add_handler!(onNPCFinishMovePath, OMPRS_OnNPCFinishMovePath);
        add_handler!(onNPCFinishMovePathPoint, OMPRS_OnNPCFinishMovePathPoint);
    }
}

#[allow(unused_variables)]
pub trait Events {
    /// เรียกใช้งานเมื่อผู้เล่นพยายามกดปุ่ม 'Spawn' หรือ 'SHIFT' ในหน้าต่างเลือกตัวละคร (Class Selection)
    fn on_player_request_spawn(&mut self, player: Player) -> bool {
        true
    }

    /// เรียกทำงานเมื่อตัวละครของผู้เล่นเกิดและปรากฏลงบนโลกของเกม (Spawn)
    fn on_player_spawn(&mut self, player: Player) {}

    /// เรียกใช้งานเมื่อมีการเชื่อมต่อโปรโตคอลมายังเซิร์ฟเวอร์ โดยจะบอกที่อยู่ IP และพอร์ต
    fn on_incoming_connection(&mut self, player: Player, ip_address: String, port: i32) {}

    /// เรียกใช้งานเมื่อผู้เล่นทำการเชื่อมต่อเข้าเซิร์ฟเวอร์สำเร็จ (`OnPlayerConnect`)
    fn on_player_connect(&mut self, player: Player) {}

    /// ทริกเกอร์เมื่อผู้เล่นหลุดหรือตัดการเชื่อมต่อออกจากเซิร์ฟเวอร์ พร้อมระบุสาเหตุ
    fn on_player_disconnect(&mut self, player: Player, reason: PeerDisconnectReason) {}

    /// เรียกใช้งานเมื่อเป้าหมายปรากฏขึ้นในระยะสายตา (Streaming) บนหน้าจอของผู้เล่นคนอื่น
    fn on_player_stream_in(&mut self, player: Player, for_player: Player) {}

    /// เรียกใช้งานเมื่อเป้าหมายหลุดออกนอกระยะสายตา (Stream Out) ของผู้เล่นคนอื่น
    fn on_player_stream_out(&mut self, player: Player, for_player: Player) {}

    /// ทริกเกอร์เมื่อผู้เล่นพิมพ์ส่งข้อความแชทปกติ
    fn on_player_text(&mut self, player: Player, message: String) -> bool {
        true
    }

    /// เรียกใช้งานเมื่อผู้เล่นพิมพ์คำสั่งขึ้นต้นด้วยเครื่องหมายทับ (`/command`) ลงในช่องแชท
    fn on_player_command_text(&mut self, player: Player, message: String) -> bool {
        false
    }

    /// รับข้อมูล Packet จาก Network
    fn on_receive_packet(
        &mut self,
        player: Player,
        id: i32,
        data_ptr: *mut u8,
        data_len: i32,
    ) -> bool {
        true
    }

    /// รับข้อมูล RPC จาก Network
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

    /// ทริกเกอร์เมื่อผู้เล่นยิงปืนไปโดนผู้เล่นอีกคน
    fn on_player_shot_player(
        &mut self,
        player: Player,
        target: Player,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// ทริกเกอร์เมื่อผู้เล่นยิงยานพาหนะ
    fn on_player_shot_vehicle(
        &mut self,
        player: Player,
        target: Vehicle,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// ทริกเกอร์เมื่อผู้เล่นยิงออบเจกต์ (Object) ตามฉาก
    fn on_player_shot_object(
        &mut self,
        player: Player,
        target: Object,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// ทริกเกอร์เมื่อผู้เล่นยิงออบเจกต์ส่วนตัวของผู้เล่น (Player Object)
    fn on_player_shot_player_object(
        &mut self,
        player: Player,
        target: PlayerObject,
        weapon: PlayerWeapon,
        origin: Vector3,
    ) -> bool {
        true
    }

    /// ทำงานเมื่อคะแนน Score ของผู้เล่นเปลี่ยนแปลง
    fn on_player_score_change(&mut self, player: Player, score: i32) {}

    /// ทำงานเมื่อข้อมูลชื่อ (Name) ของผู้เล่นถูกเปลี่ยน
    fn on_player_name_change(&mut self, player: Player, old_name: String) {}

    /// ทริกเกอร์เมื่อผู้เล่นมีการย้ายข้ามโลกจำลองระหว่างภายนอกกับภายในอาคาร (Interior)
    fn on_player_interior_change(&mut self, player: Player, new_interior: i32, old_interior: i32) {}

    /// ทำงานเมื่อผู้เล่นเปลี่ยนสภาวะ (State) เช่น จากเดินเท้าเป็นคนขับรถ, ตายเป็นเกิดใหม่
    fn on_player_state_change(
        &mut self,
        player: Player,
        new_state: PlayerState,
        old_state: PlayerState,
    ) {
    }

    /// เรียกใช้งานเมื่อปุ่มคีย์บอร์ดหรือคอนโทรลเลอร์ที่ระบบรองรับถูกกดหรือปล่อย
    fn on_player_key_state_change(&mut self, player: Player, new_keys: i32, old_keys: i32) {}

    /// ทริกเกอร์เมื่อตัวละครผู้เล่นเสียชีวิต (ไม่ว่าจะฆ่าตัวตายหรือถูกฝีมือคนอื่นฆ่า)
    fn on_player_death(&mut self, player: Player, killer: Option<Player>, reason: i32) {}

    /// ระบบแจ้งว่าผู้เล่นคนนี้ได้รับความเสียหาย (Take Damage)
    fn on_player_take_damage(
        &mut self,
        player: Player,
        from: Option<Player>,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
    }

    /// ระบบแจ้งว่าผู้เล่นคนนี้เป็นคนสร้างความเสียหายให้กับคนอื่น (Give Damage)
    fn on_player_give_damage(
        &mut self,
        player: Player,
        to: Player,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
    }

    /// เรียกใช้งานเมื่อผู้เล่นคลิกขวาปักหมุดตำแหน่ง (Waypoint) ใหม่ลงบนแผนที่ในหน้าเมนู Pause
    fn on_player_click_map(&mut self, player: Player, pos: Vector3) {}

    /// ทำงานเมื่อผู้เล่นดับเบิลคลิกชื่อผู้เล่นคนใดคนหนึ่งที่ปรากฏบนกระดานคะแนน (Scoreboard - Tab)
    fn on_player_click_player(
        &mut self,
        player: Player,
        clicked: Player,
        source: PlayerClickSource,
    ) {
    }

    /// เมื่อฟังก์ชัน `send_client_check` ฝั่งไคลเอนต์ตรวจสอบความจำแบบ Anti-cheat เสร็จสิ้น
    fn on_client_check_response(
        &mut self,
        player: Player,
        action_type: i32,
        address: i32,
        results: i32,
    ) {
    }

    /// ฟังก์ชันนี้จะถูกวนลูปเรียกซ้ำถี่ๆ ในทุกครั้งที่ตัวเกมผู้เล่นอัปเดตสถานะของตนเข้าสู่เซิร์ฟเวอร์
    /// สามารถใช้เฝ้าระวังความผิดปกติของเกราะ, พลังชีวิต หรือการสลับอาวุธแบบ Hack ได้
    fn on_player_update(&mut self, player: Player) -> bool {
        true
    }

    /// แสดงผลเมื่ออุปกรณ์ฝั่งผู้เล่นดาวน์โหลดโมเดลแบบกำหนดเองเสร็จสิ้น
    fn on_player_finished_downloading(&mut self, player: Player) {}

    /// ทำงานเมื่อเกมฝั่งผู้เล่นส่งคำร้องขอดาวน์โหลด Custom Model จากเซิร์ฟเวอร์
    fn on_player_request_download(
        &mut self,
        player: Player,
        model_type: ModelDownloadType,
        checksum: i32,
    ) -> bool {
        true
    }

    /// ทริกเกอร์เมื่อผู้เล่นชักอาวุธหรือโจมตีทำร้ายตัวแสดงแทน (Actor)
    fn on_player_give_damage_actor(
        &mut self,
        player: Player,
        actor: Actor,
        amount: f32,
        weapon: i32,
        part: BodyPart,
    ) {
    }

    /// ทริกเกอร์เมื่อตัวแสดงแทน (Actor) ปรากฏขึ้นในระยะสายตาของผู้เล่น
    fn on_actor_stream_in(&mut self, actor: Actor, player: Player) {}

    /// ทริกเกอร์เมื่อตัวแสดงแทน (Actor) หลุดออกนอกระยะสายตาของผู้เล่น
    fn on_actor_stream_out(&mut self, actor: Actor, player: Player) {}

    /// เรียกใช้งานเมื่อผู้เล่นเดินหรือขับรถเข้าสู่พิกัดวงกลมของจุดเช็คพอยต์
    fn on_player_enter_checkpoint(&mut self, player: Player) {}

    /// เรียกใช้งานเมื่อผู้เล่นเดินออกจากรัศมีจุดเช็คพอยต์
    fn on_player_leave_checkpoint(&mut self, player: Player) {}

    /// ทำงานเมื่อผู้เล่นเข้าสู่จุดเช็คพอยต์แบบสำหรับแข่งรถ (Race Checkpoint)
    fn on_player_enter_race_checkpoint(&mut self, player: Player) {}

    /// ทำงานเมื่อผู้เล่นออกจากรัศมีจุดเช็คพอยต์แบบแข่งรถ
    fn on_player_leave_race_checkpoint(&mut self, player: Player) {}

    /// ทริกเกอร์เมื่อผู้เล่นกำลังเปลี่ยนสกินและคลาสอาชีพในหน้าตัวละครงเริ่มเกม
    fn on_player_request_class(&mut self, player: Player, class_id: i32) -> bool {
        true
    }

    /// เรียกใช้งานเมื่อผู้เล่นตอบสนองกับหน้าต่างโต้ตอบ (คลิกปุ่ม, Enter, เลือกรายการ)
    fn on_dialog_response(
        &mut self,
        player: Player,
        dialog_id: i32,
        response: DialogResponse,
        list_item: i32,
        input_text: String,
    ) {
    }

    /// ทริกเกอร์เมื่อผู้เล่นย่างกรายเข้าไปในเขตพื้นที่ Gangzone
    /// หมายเหตุ: จำเป็นต้องเปิดใช้งานโหมด `use_check` ก่อน
    fn on_player_enter_gang_zone(&mut self, player: Player, zone: GangZone) {}

    /// ทริกเกอร์เมื่อผู้เล่นเดินออกจากเขตพื้นที่ Gangzone
    /// หมายเหตุ: จำเป็นต้องเปิดใช้งานโหมด `use_check` ก่อน
    fn on_player_leave_gang_zone(&mut self, player: Player, zone: GangZone) {}

    /// ทำงานเมื่อผู้เล่นคลิกเมาส์ระบุตำแหน่งเขต Gangzone บนหน้าจอแผนที่ (หมุดคลิกขวา)
    fn on_player_click_gang_zone(&mut self, player: Player, zone: GangZone) {}

    /// เรียกใช้งานเมื่อผู้เล่นเลือกรายการคำสั่งแผงเมนูวินเทจคลาสสิก
    fn on_player_selected_menu_row(&mut self, player: Player, row: i32) {}

    /// เรียกใช้งานเมื่อผู้เล่นละทิ้งแผงเมนูและกดปุ่ม Back Space ยกเลิก
    fn on_player_exited_menu(&mut self, player: Player) {}

    /// ทำงานเมื่อระบบเคลี่ยนย้ายออบเจกต์ (Object Move) ลอยเสร็จสิ้นแล้ว
    fn on_object_moved(&mut self, object: Object) {}

    /// ทำงานเมื่อระบบเคลี่ยนย้ายออบเจกต์ส่วนบุคคลลอยเสร็จสิ้นแล้ว
    fn on_player_object_moved(&mut self, player: Player, object: PlayerObject) {}

    /// ทริกเกอร์เมื่อผู้เล่นใช้เมาส์จับปรับแต่งดัดแปลงแกนเคลื่อนย้ายออบเจกต์สำเร็จ
    fn on_player_edit_object(
        &mut self,
        player: Player,
        object: Object,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
    }

    /// ทริกเกอร์เมื่อผู้เล่นปรับแต่งรายละเอียดออบเจกต์ส่วนบุคคลสำเร็จ
    fn on_player_object_edited(
        &mut self,
        player: Player,
        object: PlayerObject,
        response: ObjectEditResponse,
        offset: Vector3,
        rotation: Vector3,
    ) {
    }

    /// ทริกเกอร์เมื่อผู้เล่นปิดโหมดการแก้ไขและประกอบเครื่องประดับออบเจกต์สวมติดกระดูก (Attached Object)
    fn on_player_edit_attached_object(
        &mut self,
        player: Player,
        index: i32,
        saved: bool,
        data: ObjectAttachmentSlotData,
    ) {
    }

    /// เรียกทำงานเมื่อผู้เล่นคลิกจิ้มคลิกตัวออบเจกต์ด้วยเมาส์ (การเลือก)
    fn on_player_select_object(
        &mut self,
        player: Player,
        object: Object,
        model: i32,
        position: Vector3,
    ) {
    }

    /// เรียกทำงานเมื่อผู้เล่นคลิกจิ้มต้วออบเจกต์ส่วนบุคคลที่มีแต่ตัวของตัวเองที่เห็น
    fn on_player_object_selected(
        &mut self,
        player: Player,
        object: PlayerObject,
        model: i32,
        position: Vector3,
    ) {
    }

    /// ทริกเกอร์เมื่อผู้เล่นวิ่งเข้าไปเก็บเครื่องรางไอเทม (Pickup) หายวับไป
    fn on_player_pick_up_pickup(&mut self, player: Player, pickup: Pickup) {}

    /// ทำงานเมื่อผู้เล่นลากเมาส์คลิกคลิกกราฟิก Textdraw ยกเลิกแล้ว (หรือหมดเวลา)
    fn on_player_cancel_text_draw_selection(&mut self, player: Player) -> bool {
        true
    }

    /// ทำงานเมื่อผู้เล่นละทิ้งยกเลิกเลือกการเข้ากันได้กับ Textdraw ส่วนบุคคล
    fn on_player_cancel_player_text_draw_selection(&mut self, player: Player) -> bool {
        true
    }

    /// แจ้งระบบว่าผู้เล่นคลิกเลือกกราฟิกข้อความ Textdraw บนหน้าจอ
    fn on_player_click_text_draw(&mut self, player: Player, textdraw: TextDraw) {}

    /// แจ้งระบบว่ามีการคลิปป้ายกราฟิกแบนเนอร์ของ Player Textdraw
    fn on_player_click_player_text_draw(&mut self, player: Player, textdraw: PlayerTextDraw) {}

    /// ทริกเกอร์เมื่อตัวเอนจิ้นของเกมเริ่มดึงรถคันใดคันหนึ่งขึ้นมาสู่รัศมีสายตาผู้เล่น
    fn on_vehicle_stream_in(&mut self, vehicle: Vehicle, player: Player) {}

    /// ทริกเกอร์เมื่อตัวเอนจิ้นปลดและหยุดเรนเดอร์รถคันใดคันหนึ่งเพราะหลุดพ้นสายตา
    fn on_vehicle_stream_out(&mut self, vehicle: Vehicle, player: Player) {}

    /// ทำงานเมื่อยานพาหนะเสียหายและพังพินาศจนระเบิด หรือจมน้ำ
    fn on_vehicle_death(&mut self, vehicle: Vehicle, player: Player) {}

    /// ทริกเกอร์วินาทีที่ผู้เล่นทำท่าทางเริ่มเอื้อมเปิดประตูเตรียมขึ้นรถ (แต่ยังไม่ได้เข้า)
    fn on_player_enter_vehicle(&mut self, player: Player, vehicle: Vehicle, passenger: bool) {}

    /// ทริกเกอร์เมื่อผู้เล่นเปิดประตูเดินลงมาจากรถ
    fn on_player_exit_vehicle(&mut self, player: Player, vehicle: Vehicle) {}

    /// ระบบบันทึกร่องรอยการบุบ ประตูหลุด หรือการเปลี่ยนความเสียหายภายนอกของรถ
    fn on_vehicle_damage_status_update(&mut self, vehicle: Vehicle, player: Player) {}

    /// เรียกใช้งานเมื่อผู้เล่นเปลี่ยนลวดลายสติกเกอร์ (Paintjob) ของรถในอู่ Mod Shop
    fn on_vehicle_paint_job(&mut self, player: Player, vehicle: Vehicle, paintjob: i32) -> bool {
        true
    }

    /// เรียกใช้งานเมื่อผู้เล่นติดชิ้นส่วนกันชน หรือท่อไอเสียแต่งเติมให้ยานพาหนะ
    fn on_vehicle_mod(&mut self, player: Player, vehicle: Vehicle, component: i32) -> bool {
        true
    }

    /// แจ้งว่าผู้เล่นเปลี่ยนสีรถ ทาสีใหม่ และกำลังขับพ้นปากประตูอู่ Mod Shop
    fn on_vehicle_respray(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        colour1: i32,
        colour2: i32,
    ) -> bool {
        true
    }

    /// เรียกทำงานเมื่อยานพาหนะวิ่งเข้าจอดหรือถอยออกจากอู่ Mod Shop
    fn on_enter_exit_mod_shop(&mut self, player: Player, enterexit: bool, interior_id: i32) {}

    /// ทริกเกอร์เมื่อรถที่ระบุเสกเวียนว่ายถือกำเนิดขึ้นมาบนท้องถนน (Respawn)
    fn on_vehicle_spawn(&mut self, vehicle: Vehicle) {}

    /// แจ้งระบบเมื่อพิกัดของยานมพาหนะไร้คนขับหรือที่ผู้เล่นโดยสารอยู่มีการอัปเดตซิงก์ใหม่
    fn on_unoccupied_vehicle_update(
        &mut self,
        vehicle: Vehicle,
        player: Player,
        update_data: UnoccupiedVehicleUpdate,
    ) -> bool {
        true
    }

    /// แจ้งว่าพ่วงบรรทุกของถูกดึงพ่วงพิกัดอัปเทดตามยานพาหนะหลัก
    fn on_trailer_update(&mut self, player: Player, vehicle: Vehicle) -> bool {
        true
    }

    /// ทริกเกอร์เมื่อตัวต้านทานไฟไซเรนรถตำรวจของเกมดับหรือถูกเปิดใช้งาน
    fn on_vehicle_siren_state_change(
        &mut self,
        player: Player,
        vehicle: Vehicle,
        sirenstate: i32,
    ) -> bool {
        true
    }

    /// ทริกเกอร์เมื่อมีคำสั่งถูกพิมพ์ใน server console (`badret = true`)
    fn on_console_text(&mut self, command: String, parameters: String) -> bool {
        false
    }

    /// ทริกเกอร์เมื่อมีผู้ควบคุมป้อนคำสั่งเข้ามาผ่านระบบ RCON Remote เครือข่าย หรือผ่านโปรแกรม Console
    fn on_rcon_command(&mut self, cmd: String) -> bool {
        true
    }

    /// ตรวจจับการเดาสุ่มรหัสผ่าน (Login Rate) ในการเจาะเข้า RCON ของผู้ไม่หวังดี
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
