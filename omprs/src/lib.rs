//! Rust SDK for developing open.mp gamemodes

#[macro_use]
pub mod runtime;

pub mod api;
pub mod logger;

pub use api::*;
pub use logger::*;
pub use omprs_core::ComponentVersion;
pub use omprs_core::OMPRS_COMPONENT_CREATE as Component_Create;
pub use omprs_core::gen_uid;
pub use omprs_core::types;
pub use omprs_core::{
    init_functions, main, Events, Colour,
    register_app, BEVY_APP, queue_api_call, execute_on_main, Runtime,
};
pub use omprs_core::bevy::*;

// Re-export Bevy crates for the gamemode developer
pub use bevy_app;
pub use bevy_ecs;
pub use bevy_log;

/// สารบัญการดึงข้อมูลและประเภทออบเจกต์หลัก (Prelude)
/// 
/// ออกแบบมาเพื่อเป็นจุดรวมการนำเข้าไลบรารีของฝั่งผู้พัฒนาเกมโหมด
/// ช่วยลดความยาว ความซับซ้อน และการสั่ง `use` หลายบรรทัด
pub mod prelude {
    // 1. นำเข้า Bevy Preludes ที่จำเป็น
    pub use bevy_app::{App, Plugin};
    pub use bevy_ecs::prelude::*;
    pub use bevy_log::{info, warn, error, debug, trace, LogPlugin};

    // 2. นำเข้าเครดิตแกนกลางและระบบมาโคร
    pub use crate::{main, register_app, execute_on_main};
    pub use omprs_core::types::colour::Colour;
    pub use omprs_core::types::vector::Vector3;

    // 3. นำเข้า EventReturn สำหรับส่งค่า FFI
    pub use omprs_core::bevy::EventReturn;

    // 4. นำเข้าออบเจกต์เหตุการณ์ Bevy Events ทั้ง 73 ตัวของ open.mp
    pub use omprs_core::bevy::{
        PlayerRequestSpawnEvent, PlayerSpawnEvent, IncomingConnectionEvent,
        PlayerConnectEvent, PlayerDisconnectEvent, PlayerStreamInEvent,
        PlayerStreamOutEvent, PlayerTextEvent, PlayerCommandTextEvent,
        ReceivePacketEvent, ReceiveRpcEvent, PlayerShotMissedEvent,
        PlayerShotPlayerEvent, PlayerShotVehicleEvent, PlayerShotObjectEvent,
        PlayerShotPlayerObjectEvent, PlayerScoreChangeEvent, PlayerNameChangeEvent,
        PlayerInteriorChangeEvent, PlayerStateChangeEvent, PlayerKeyStateChangeEvent,
        PlayerDeathEvent, PlayerTakeDamageEvent, PlayerGiveDamageEvent,
        PlayerClickMapEvent, PlayerClickPlayerEvent, ClientCheckResponseEvent,
        PlayerUpdateEvent, PlayerFinishedDownloadingEvent, PlayerRequestDownloadEvent,
        PlayerGiveDamageActorEvent, ActorStreamInEvent, ActorStreamOutEvent,
        PlayerEnterCheckpointEvent, PlayerLeaveCheckpointEvent, PlayerEnterRaceCheckpointEvent,
        PlayerLeaveRaceCheckpointEvent, PlayerRequestClassEvent, DialogResponseEvent,
        PlayerEnterGangZoneEvent, PlayerLeaveGangZoneEvent, PlayerClickGangZoneEvent,
        PlayerSelectedMenuRowEvent, PlayerExitedMenuEvent, ObjectMovedEvent,
        PlayerObjectMovedEvent, PlayerEditObjectEvent, PlayerObjectEditedEvent,
        PlayerEditAttachedObjectEvent, PlayerSelectObjectEvent, PlayerObjectSelectedEvent,
        PlayerPickUpPickupEvent, PlayerCancelTextDrawSelectionEvent,
        PlayerCancelPlayerTextDrawSelectionEvent, PlayerClickTextDrawEvent,
        PlayerClickPlayerTextDrawEvent, VehicleStreamInEvent, VehicleStreamOutEvent,
        VehicleDeathEvent, PlayerEnterVehicleEvent, PlayerExitVehicleEvent,
        VehicleDamageStatusUpdateEvent, VehiclePaintJobEvent, VehicleModEvent,
        VehicleResprayEvent, EnterExitModShopEvent, VehicleSpawnEvent,
        UnoccupiedVehicleUpdateEvent, TrailerUpdateEvent, VehicleSirenStateChangeEvent,
        RconCommandEvent, RconLoginAttemptEvent, TickEvent,
    };

    // 5. นำเข้าประเภทข้อมูล (Types) จาก GDK C-API ของแต่ละระบบ
    pub use omprs_core::players::{Player, PlayerWeapon, PlayerState, BodyPart, PlayerClickSource};
    pub use omprs_core::vehicles::{Vehicle, UnoccupiedVehicleUpdate};
    pub use omprs_core::objects::{Object, PlayerObject, ObjectAttachmentSlotData, ObjectEditResponse};
    pub use omprs_core::actors::Actor;
    pub use omprs_core::npc::NPC;
    pub use omprs_core::pickups::Pickup;
    pub use omprs_core::textdraws::{TextDraw, PlayerTextDraw};
    pub use omprs_core::dialogs::DialogResponse;
    pub use omprs_core::models::ModelDownloadType;

    // 6. นำเข้า Native API functions สำหรับการเรียกสั่งงานในระบบ
    pub use crate::api::*;
}
