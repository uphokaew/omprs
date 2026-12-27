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
pub use omprs_core::runtime::{
    DeltaTime, TickStats, TickTimer, defer, defer_world, flush_api_queue, spawn_player_task,
    spawn_task,
};

// Re-export Bevy crates and `log` for the gamemode developer
pub use bevy_app;
pub use bevy_ecs;
pub use log;

/// Prelude re-exporting the most commonly used `omprs` types, events, and helpers.
///
/// Intended for wildcard import (`use omprs::prelude::*;`) in gamemode crates
/// to avoid repeating long lists of individual `use` statements.
pub mod prelude {
    // 1. Bevy ECS prelude & re-exported crates (`log::*`, `bevy_ecs::*`, `bevy_app::*`).
    pub use bevy_app::{self, App, FixedUpdate, Plugin, Startup, Update};
    pub use bevy_ecs::{self, prelude::*};
    pub use log;

    // 2. Core runtime exports and procedural macros.
    pub use crate::{BevyTickConfig, main, register_app};
    pub use omprs_core::types::colour::Colour;
    pub use omprs_core::types::vector::{Vector2, Vector3, Vector4};

    // 3. Event return handle for cancellable/boolean callbacks.
    pub use omprs_core::bevy::EventReturn;

    // 4. Bevy event structs mirroring open.mp callbacks.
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

    // 5. Entity wrappers and C-API data types.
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

    // 6. Native API helper module.
    pub use crate::api::*;
}
