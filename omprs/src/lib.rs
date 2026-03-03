//! Rust SDK for developing open.mp gamemodes
#[macro_use]
pub mod runtime;

pub use ::tokio;

pub mod events {
    pub use omprs_core::Events;
}

pub mod actors {
    pub use omprs_core::actors::{Actor, ActorSpawnData};
}

pub mod checkpoint {
    pub use omprs_core::checkpoints::{
        PlayerCheckPointData, PlayerRaceCheckPointData, RaceCheckpointType,
    };
}

pub mod classes {
    pub use omprs_core::classes::{Class, PlayerClass};
}

pub mod core {
    pub use omprs_core::core::functions::{
        All_CreateExplosion as create_explosion_for_all,
        All_EnableStuntBonus as enable_stunt_bonus_for_all,
        All_SendClientMessage as send_client_message_to_all,
        All_SendDeathMessage as send_death_message, Core_AddRule as add_rule,
        Core_AllowAdminTeleport as allow_admin_teleport,
        Core_AllowInteriorWeapons as allow_interior_weapons,
        Core_AllowNickNameCharacter as allow_nick_name_character,
        Core_AreAllAnimationsEnabled as are_all_animations_enabled,
        Core_AreInteriorWeaponsAllowed as are_interior_weapons_allowed,
        Core_BlockIpAddress as block_ip_address, Core_BroadcastPacket as broadcast_packet,
        Core_BroadcastRPC as broadcast_rpc, Core_ClearBanList as clear_ban_list,
        Core_DisableEntryExitMarkers as disable_interior_enter_exits,
        Core_DisableNameTagsLOS as disable_name_tags_los,
        Core_EnableAllAnimations as enable_all_animations,
        Core_EnableZoneNames as enable_zone_names, Core_GameMode_SetText as set_game_mode_text,
        Core_GetGravity as get_gravity, Core_GetWeaponName as get_weapon_name,
        Core_GetWeaponSlot as get_weapon_slot, Core_GetWeather as get_weather,
        Core_GetWorldTime as get_world_time, Core_HideGameTextForAll as hide_game_text_for_all,
        Core_IsAdminTeleportAllowed as is_admin_teleport_allowed,
        Core_IsAnimationLibraryValid as is_animation_library_valid,
        Core_IsChatTextReplacementToggled as is_chat_text_replacement_toggled,
        Core_IsIpAddressBanned as is_ip_address_banned,
        Core_IsNickNameCharacterAllowed as is_nick_name_character_allowed,
        Core_IsNickNameValid as is_nick_name_valid, Core_IsValidRule as is_valid_rule,
        Core_Log as log, Core_MaxPlayers as max_players, Core_NetworkStats as network_stats,
        Core_RemoveRule as remove_rule, Core_SendRconCommand as send_rcon_command,
        Core_ServerTickRate as server_tick_rate, Core_SetChatRadius as set_chat_radius,
        Core_SetDeathDropAmount as set_death_drop_amount, Core_SetGravity as set_gravity,
        Core_SetMarkerRadius as set_marker_radius,
        Core_SetNameTagsDrawDistance as set_name_tags_draw_distance,
        Core_SetWeather as set_weather, Core_SetWorldTime as set_world_time,
        Core_ShowGameTextForAll as game_text_for_all, Core_ShowNameTags as show_name_tags,
        Core_ShowPlayerMarkers as show_player_markers, Core_TickCount as tick_count,
        Core_ToggleChatTextReplacement as toggle_chat_text_replacement,
        Core_UnBlockIpAddress as unblock_ip_address, Core_UsePedAnims as use_ped_anims,
    };
}

pub mod dialogs {
    pub use omprs_core::dialogs::{DialogResponse, DialogStyle};
}

pub mod gangzones {
    pub use omprs_core::gangzones::{GangZone, GangZonePos};
}

pub mod menus {
    pub use omprs_core::menus::Menu;
}

pub mod models {
    pub use omprs_core::models::{ModelDownloadType, functions::*};
}

pub mod npc {
    pub use omprs_core::npc::NPC;
}

pub mod objects {
    pub use omprs_core::objects::{
        Object, ObjectAttachmentData, ObjectAttachmentSlotData, ObjectAttachmentType,
        ObjectEditResponse, ObjectMaterialData, ObjectMaterialSize, ObjectMaterialTextAlign,
        ObjectMaterialType, ObjectMoveData, PlayerObject,
    };
}

pub mod pickups {
    pub use omprs_core::pickups::Pickup;
}

pub mod players {
    pub use omprs_core::players::{
        BodyPart, ClientVersion, MapIconStyle, Player, PlayerAimData, PlayerAnimationData,
        PlayerAnimationSyncType, PlayerBulletData, PlayerBulletHitType, PlayerCameraCutType,
        PlayerClickSource, PlayerFightingStyle, PlayerKeyData, PlayerKeys, PlayerNameStatus,
        PlayerSpecialAction, PlayerSpectateData, PlayerSpectateMode, PlayerState,
        PlayerSurfingData, PlayerWeapon, PlayerWeaponSkill, PlayerWeaponState, SpectateType,
        WeaponSlotData, WeaponSlots,
    };
}

pub mod textdraws {
    pub use omprs_core::textdraws::{
        PlayerTextDraw, TextDraw, TextDrawAlignmentTypes, TextDrawStyle,
    };
}

pub mod textlabels {
    pub use omprs_core::textlabels::{PlayerTextLabel, TextLabel, TextLabelAttachmentData};
}

pub mod vehicles {
    pub use omprs_core::vehicles::{
        UnoccupiedVehicleUpdate, Vehicle, VehicleDamageStatusData, VehicleMatrix, VehicleParams,
        VehicleSpawnData,
    };
}

pub use omprs_core::ComponentVersion;
pub use omprs_core::OMPRS_COMPONENT_CREATE as Component_Create;
pub use omprs_core::gen_uid;
pub use omprs_core::{init_functions, main, types};
