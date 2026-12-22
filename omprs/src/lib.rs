//! Rust SDK for developing open.mp gamemodes

#[macro_use]
pub mod runtime;

pub mod api;
pub mod logger;

pub use api::*;
pub use logger::*;
pub use omprs_core::ComponentVersion;
pub use omprs_core::OMPRS_COMPONENT_CREATE as Component_Create;
pub use omprs_core::bevy::*;
pub use omprs_core::gen_uid;
pub use omprs_core::types;
pub use omprs_core::{
    BEVY_APP, BevyTickConfig, Colour, Events, Runtime, init_functions, main, queue_api_call,
    register_app,
};

// Re-export Bevy crates for the gamemode developer
pub use bevy_app;
pub use bevy_ecs;

/// สารบัญการดึงข้อมูลและประเภทออบเจกต์หลัก (Prelude)
///
/// ออกแบบมาเพื่อเป็นจุดรวมการนำเข้าไลบรารีของฝั่งผู้พัฒนาเกมโหมด
/// ช่วยลดความยาว ความซับซ้อน และการสั่ง `use` หลายบรรทัด
pub mod prelude {
    // 1. นำเข้า Bevy Preludes ที่จำเป็น
    pub use bevy_app::{App, Plugin};
    pub use bevy_ecs::prelude::*;

    // 2. นำเข้าเครดิตแกนกลางและระบบมาโคร
    pub use crate::{BevyTickConfig, main, register_app};
    pub use omprs_core::types::colour::Colour;
    pub use omprs_core::types::vector::{Vector2, Vector3, Vector4};

    // 3. นำเข้า EventReturn สำหรับส่งค่า FFI
    pub use omprs_core::bevy::EventReturn;

    // 4. นำเข้าออบเจกต์เหตุการณ์ Bevy Events ทั้ง 73 ตัวของ open.mp
    pub use omprs_core::bevy::{
        ActorStreamInEvent, ActorStreamOutEvent, ClientCheckResponseEvent, DialogResponseEvent,
        EnterExitModShopEvent, IncomingConnectionEvent, ObjectMovedEvent,
        PlayerCancelPlayerTextDrawSelectionEvent, PlayerCancelTextDrawSelectionEvent,
        PlayerClickGangZoneEvent, PlayerClickMapEvent, PlayerClickPlayerEvent,
        PlayerClickPlayerTextDrawEvent, PlayerClickTextDrawEvent, PlayerCommandTextEvent,
        PlayerConnectEvent, PlayerDeathEvent, PlayerDisconnectEvent, PlayerEditAttachedObjectEvent,
        PlayerEditObjectEvent, PlayerEnterCheckpointEvent, PlayerEnterGangZoneEvent,
        PlayerEnterRaceCheckpointEvent, PlayerEnterVehicleEvent, PlayerExitVehicleEvent,
        PlayerExitedMenuEvent, PlayerFinishedDownloadingEvent, PlayerGiveDamageActorEvent,
        PlayerGiveDamageEvent, PlayerInteriorChangeEvent, PlayerKeyStateChangeEvent,
        PlayerLeaveCheckpointEvent, PlayerLeaveGangZoneEvent, PlayerLeaveRaceCheckpointEvent,
        PlayerNameChangeEvent, PlayerObjectEditedEvent, PlayerObjectMovedEvent,
        PlayerObjectSelectedEvent, PlayerPickUpPickupEvent, PlayerRequestClassEvent,
        PlayerRequestDownloadEvent, PlayerRequestSpawnEvent, PlayerScoreChangeEvent,
        PlayerSelectObjectEvent, PlayerSelectedMenuRowEvent, PlayerShotMissedEvent,
        PlayerShotObjectEvent, PlayerShotPlayerEvent, PlayerShotPlayerObjectEvent,
        PlayerShotVehicleEvent, PlayerSpawnEvent, PlayerStateChangeEvent, PlayerStreamInEvent,
        PlayerStreamOutEvent, PlayerTakeDamageEvent, PlayerTextEvent, PlayerUpdateEvent,
        RconCommandEvent, RconLoginAttemptEvent, ReceivePacketEvent, ReceiveRpcEvent, TickEvent,
        TrailerUpdateEvent, UnoccupiedVehicleUpdateEvent, VehicleDamageStatusUpdateEvent,
        VehicleDeathEvent, VehicleModEvent, VehiclePaintJobEvent, VehicleResprayEvent,
        ConsoleTextEvent, NpcChangeNodeEvent, NpcCreateEvent, NpcDeathEvent, NpcDestroyEvent,
        NpcFinishMoveEvent, NpcFinishMovePathEvent, NpcFinishMovePathPointEvent,
        NpcFinishNodeEvent, NpcFinishNodePointEvent, NpcGiveDamageEvent, NpcPlaybackEndEvent,
        NpcPlaybackStartEvent, NpcRespawnEvent, NpcShotMissedEvent, NpcShotNpcEvent,
        NpcShotObjectEvent, NpcShotPlayerEvent, NpcShotPlayerObjectEvent, NpcShotVehicleEvent,
        NpcSpawnEvent, NpcTakeDamageEvent, NpcWeaponStateChangeEvent,
        VehicleSirenStateChangeEvent, VehicleSpawnEvent, VehicleStreamInEvent,
        VehicleStreamOutEvent,
    };

    // 5. นำเข้าประเภทข้อมูล (Types) จาก GDK C-API ของแต่ละระบบ
    pub use omprs_core::actors::{Actor, ActorSpawnData};
    pub use omprs_core::checkpoints::{
        PlayerCheckPointData, PlayerRaceCheckPointData, RaceCheckpointType,
    };
    pub use omprs_core::classes::{Class, PlayerClass};
    pub use omprs_core::dialogs::{DialogResponse, DialogStyle};
    pub use omprs_core::gangzones::{GangZone, GangZonePos};
    pub use omprs_core::menus::Menu;
    pub use omprs_core::models::ModelDownloadType;
    pub use omprs_core::npc::NPC;
    pub use omprs_core::objects::{
        Object, ObjectAttachmentData, ObjectAttachmentSlotData, ObjectAttachmentType,
        ObjectEditResponse, ObjectMaterialData, ObjectMaterialSize, ObjectMaterialTextAlign,
        ObjectMaterialType, ObjectMoveData, PlayerObject,
    };
    pub use omprs_core::pickups::Pickup;
    pub use omprs_core::players::{
        BodyPart, ClientVersion, MapIconStyle, Player, PlayerAnimationData, PlayerAnimationSyncType,
        PlayerBulletData, PlayerBulletHitType, PlayerCameraCutType, PlayerClickSource,
        PlayerFightingStyle, PlayerKeyData, PlayerNameStatus, PlayerSpecialAction, PlayerSpectateMode,
        PlayerState, PlayerSurfingData, PlayerWeapon, PlayerWeaponSkill, PlayerWeaponState,
        SpectateType, WeaponSlotData,
    };
    pub use omprs_core::textdraws::{PlayerTextDraw, TextDraw, TextDrawAlignmentTypes, TextDrawStyle};
    pub use omprs_core::textlabels::{PlayerTextLabel, TextLabel, TextLabelAttachmentData};
    pub use omprs_core::vehicles::{
        UnoccupiedVehicleUpdate, Vehicle, VehicleDamageStatusData, VehicleMatrix, VehicleParams,
        VehicleSpawnData,
    };

    // 6. นำเข้า Native API functions สำหรับการเรียกสั่งงานในระบบ
    pub use crate::api::*;
}
