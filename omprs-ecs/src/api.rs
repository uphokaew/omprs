//! Re-exports of low-level open.mp SDK types, helpers, and native bindings.
//!
//! Groups core structures and C-API wrappers so gamemodes can import them ergonomically.

pub use omprs_ecs_core::actors::{Actor, ActorSpawnData};
pub use omprs_ecs_core::checkpoints::{
    PlayerCheckPointData, PlayerRaceCheckPointData, RaceCheckpointType,
};
pub use omprs_ecs_core::classes::{Class, PlayerClass};
pub use omprs_ecs_core::dialogs::{DialogResponse, DialogStyle};
pub use omprs_ecs_core::gangzones::{GangZone, GangZonePos};
pub use omprs_ecs_core::menus::Menu;
pub use omprs_ecs_core::models::{ModelDownloadType, functions::*};
pub use omprs_ecs_core::npc::NPC;
pub use omprs_ecs_core::objects::{
    Object, ObjectAttachmentData, ObjectAttachmentSlotData, ObjectAttachmentType,
    ObjectEditResponse, ObjectMaterialData, ObjectMaterialSize, ObjectMaterialTextAlign,
    ObjectMaterialType, ObjectMoveData, PlayerObject,
};
pub use omprs_ecs_core::pickups::Pickup;
pub use omprs_ecs_core::players::{
    BodyPart, ClientVersion, MapIconStyle, Player, PlayerAnimationData, PlayerAnimationSyncType,
    PlayerBulletData, PlayerBulletHitType, PlayerCameraCutType, PlayerClickSource,
    PlayerFightingStyle, PlayerKeyData, PlayerNameStatus, PlayerSpecialAction, PlayerSpectateMode,
    PlayerState, PlayerSurfingData, PlayerWeapon, PlayerWeaponSkill, PlayerWeaponState,
    SpectateType, WeaponSlotData,
};
pub use omprs_ecs_core::textdraws::{PlayerTextDraw, TextDraw, TextDrawAlignmentTypes, TextDrawStyle};
pub use omprs_ecs_core::textlabels::{PlayerTextLabel, TextLabel, TextLabelAttachmentData};
pub use omprs_ecs_core::vehicles::{
    UnoccupiedVehicleUpdate, Vehicle, VehicleDamageStatusData, VehicleMatrix, VehicleParams,
    VehicleSpawnData,
};


pub use omprs_ecs_core::events::{remove_all_event_handlers, remove_event_handler};
pub use omprs_ecs_core::core::functions::{
    Config_GetAsBool as config_get_as_bool, Config_GetAsFloat as config_get_as_float,
    Config_GetAsInt as config_get_as_int, Config_GetAsString as config_get_as_string,
    Recording_Start as recording_start, Recording_Stop as recording_stop,
    All_CreateExplosion as create_explosion_for_all,
    All_EnableStuntBonus as enable_stunt_bonus_for_all,
    All_SendClientMessage as send_client_message_to_all,
    All_SendDeathMessage as send_death_message, Core_AddRule as add_rule,
    Core_AllowAdminTeleport as allow_admin_teleport,
    Core_AllowInteriorWeapons as allow_interior_weapons,
    Core_AllowNickNameCharacter as allow_nick_name_character,
    Core_AreAllAnimationsEnabled as are_all_animations_enabled,
    Core_AreInteriorWeaponsAllowed as are_interior_weapons_allowed,
    Core_BlockIpAddress as block_ip_address, Core_ClearBanList as clear_ban_list,
    Core_DisableEntryExitMarkers as disable_interior_enter_exits,
    Core_DisableNameTagsLOS as disable_name_tags_los,
    Core_EnableAllAnimations as enable_all_animations, Core_EnableZoneNames as enable_zone_names,
    Core_GameMode_SetText as set_game_mode_text, Core_GetGravity as get_gravity,
    Core_GetWeaponName as get_weapon_name, Core_GetWeaponSlot as get_weapon_slot,
    Core_GetWeather as get_weather, Core_GetWorldTime as get_world_time,
    Core_HideGameTextForAll as hide_game_text_for_all,
    Core_IsAdminTeleportAllowed as is_admin_teleport_allowed,
    Core_IsAnimationLibraryValid as is_animation_library_valid,
    Core_IsChatTextReplacementToggled as is_chat_text_replacement_toggled,
    Core_IsIpAddressBanned as is_ip_address_banned,
    Core_IsNickNameCharacterAllowed as is_nick_name_character_allowed,
    Core_IsNickNameValid as is_nick_name_valid, Core_IsValidRule as is_valid_rule, Core_Log as log,
    Core_MaxPlayers as max_players, Core_NetworkStats as network_stats,
    Core_RemoveRule as remove_rule, Core_SendRconCommand as send_rcon_command,
    Core_ServerTickRate as server_tick_rate, Core_SetChatRadius as set_chat_radius,
    Core_SetDeathDropAmount as set_death_drop_amount, Core_SetGravity as set_gravity,
    Core_SetMarkerRadius as set_marker_radius,
    Core_SetNameTagsDrawDistance as set_name_tags_draw_distance, Core_SetWeather as set_weather,
    Core_SetWorldTime as set_world_time, Core_ShowGameTextForAll as game_text_for_all,
    Core_ShowNameTags as show_name_tags, Core_ShowPlayerMarkers as show_player_markers,
    Core_TickCount as tick_count, Core_ToggleChatTextReplacement as toggle_chat_text_replacement,
    Core_UnBlockIpAddress as unblock_ip_address, Core_UsePedAnims as use_ped_anims,
};

pub use omprs_ecs_core::bevy::{
    ConsoleTextEvent, NpcChangeNodeEvent, NpcCreateEvent, NpcDeathEvent, NpcDestroyEvent,
    NpcFinishMoveEvent, NpcFinishMovePathEvent, NpcFinishMovePathPointEvent, NpcFinishNodeEvent,
    NpcFinishNodePointEvent, NpcGiveDamageEvent, NpcPlaybackEndEvent, NpcPlaybackStartEvent,
    NpcRespawnEvent, NpcShotMissedEvent, NpcShotNpcEvent, NpcShotObjectEvent, NpcShotPlayerEvent,
    NpcShotPlayerObjectEvent, NpcShotVehicleEvent, NpcSpawnEvent, NpcTakeDamageEvent,
    NpcWeaponStateChangeEvent,
};
