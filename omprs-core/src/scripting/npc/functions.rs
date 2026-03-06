use super::NPC;
use crate::{objects::Object, players::Player, vehicles::Vehicle};
use omprs_macros::native;
native!(NPC_Connect, name : str, script : str, -> bool);
native!(NPC_Create, name : str, id : mut i32, -> struct NPC);
native!(NPC_Destroy, npc : struct NPC, -> bool);
native!(NPC_FromID, npcid : i32, -> struct NPC);
native!(NPC_GetID, npc : struct NPC, -> i32);
native!(NPC_IsValid, npc : struct NPC, -> bool);
native!(NPC_GetPlayer, npc : struct NPC, -> struct Player);
native!(NPC_Spawn, npc : struct NPC, -> bool);
native!(NPC_Respawn, npc : struct NPC, -> bool);
native!(NPC_SetPos, npc : struct NPC, x : f32, y : f32, z : f32, -> bool);
native!(NPC_GetPos, npc : struct NPC, x : mut f32, y : mut f32, z : mut f32, -> bool);
native!(NPC_SetRot, npc : struct NPC, rx : f32, ry : f32, rz : f32, -> bool);
native!(NPC_GetRot, npc : struct NPC, rx : mut f32, ry : mut f32, rz : mut f32, -> bool);
native!(NPC_SetFacingAngle, npc : struct NPC, angle : f32, -> bool);
native!(NPC_GetFacingAngle, npc : struct NPC, angle : mut f32, -> bool);
native!(NPC_SetVirtualWorld, npc : struct NPC, virtual_world : i32, -> bool);
native!(NPC_GetVirtualWorld, npc : struct NPC, -> i32);
native!(NPC_SetInterior, npc : struct NPC, interior : i32, -> bool);
native!(NPC_GetInterior, npc : struct NPC, -> i32);
native!(
    NPC_Move, npc : struct NPC, x : f32, y : f32, z : f32, move_type : i32, move_speed :
    f32, stop_range : f32, -> bool
);
native!(
    NPC_MoveToPlayer, npc : struct NPC, player : struct Player, move_type : i32,
    move_speed : f32, stop_range : f32, pos_check_update_delay : i32, auto_restart :
    bool, -> bool
);
native!(NPC_StopMove, npc : struct NPC, -> bool);
native!(NPC_IsMoving, npc : struct NPC, -> bool);
native!(NPC_SetSkin, npc : struct NPC, model : i32, -> bool);
native!(NPC_IsStreamedIn, npc : struct NPC, player : struct Player, -> bool);
native!(NPC_IsAnyStreamedIn, npc : struct NPC, -> bool);
native!(NPC_GetAll, npcs_arr : mut i32, max_np_cs : i32, -> i32);
native!(NPC_SetHealth, npc : struct NPC, health : f32, -> bool);
native!(NPC_GetHealth, npc : struct NPC, -> f32);
native!(NPC_SetArmour, npc : struct NPC, armour : f32, -> bool);
native!(NPC_GetArmour, npc : struct NPC, -> f32);
native!(NPC_IsDead, npc : struct NPC, -> bool);
native!(NPC_SetInvulnerable, npc : struct NPC, toggle : bool, -> bool);
native!(NPC_IsInvulnerable, npc : struct NPC, -> bool);
native!(NPC_SetWeapon, npc : struct NPC, weapon : u8, -> bool);
native!(NPC_GetWeapon, npc : struct NPC, -> u8);
native!(NPC_SetAmmo, npc : struct NPC, ammo : i32, -> bool);
native!(NPC_GetAmmo, npc : struct NPC, -> i32);
native!(NPC_SetAmmoInClip, npc : struct NPC, ammo : i32, -> bool);
native!(NPC_GetAmmoInClip, npc : struct NPC, -> i32);
native!(NPC_EnableReloading, npc : struct NPC, enable : bool, -> bool);
native!(NPC_IsReloadEnabled, npc : struct NPC, -> bool);
native!(NPC_IsReloading, npc : struct NPC, -> bool);
native!(NPC_EnableInfiniteAmmo, npc : struct NPC, enable : bool, -> bool);
native!(NPC_IsInfiniteAmmoEnabled, npc : struct NPC, -> bool);
native!(NPC_GetWeaponState, npc : struct NPC, -> i32);
native!(
    NPC_SetKeys, npc : struct NPC, up_and_down : u16, left_and_right : u16, keys : u16,
    -> bool
);
native!(
    NPC_GetKeys, npc : struct NPC, up_and_down : mut u16, left_and_right : mut u16, keys
    : mut u16, -> bool
);
native!(NPC_SetWeaponSkillLevel, npc : struct NPC, skill : u8, level : i32, -> bool);
native!(NPC_GetWeaponSkillLevel, npc : struct NPC, skill : i32, -> i32);
native!(NPC_MeleeAttack, npc : struct NPC, time : i32, secondary_attack : bool, -> bool);
native!(NPC_StopMeleeAttack, npc : struct NPC, -> bool);
native!(NPC_IsMeleeAttacking, npc : struct NPC, -> bool);
native!(NPC_SetFightingStyle, npc : struct NPC, style : i32, -> bool);
native!(NPC_GetFightingStyle, npc : struct NPC, -> i32);
native!(
    NPC_Shoot, npc : struct NPC, weapon : u8, hit_id : i32, hit_type : i32, end_x : f32,
    end_y : f32, end_z : f32, offset_x : f32, offset_y : f32, offset_z : f32, is_hit :
    bool, check_in_between_flags : u8, -> bool
);
native!(NPC_IsShooting, npc : struct NPC, -> bool);
native!(
    NPC_AimAt, npc : struct NPC, x : f32, y : f32, z : f32, shoot : bool, shoot_delay :
    i32, update_angle : bool, offset_from_x : f32, offset_from_y : f32, offset_from_z :
    f32, check_in_between_flags : u8, -> bool
);
native!(
    NPC_AimAtPlayer, npc : struct NPC, at_player : struct Player, shoot : bool,
    shoot_delay : i32, update_angle : bool, offset_x : f32, offset_y : f32, offset_z :
    f32, offset_from_x : f32, offset_from_y : f32, offset_from_z : f32,
    check_in_between_flags : u8, -> bool
);
native!(NPC_StopAim, npc : struct NPC, -> bool);
native!(NPC_IsAiming, npc : struct NPC, -> bool);
native!(NPC_IsAimingAtPlayer, npc : struct NPC, at_player : struct Player, -> bool);
native!(NPC_SetWeaponAccuracy, npc : struct NPC, weapon : i32, accuracy : f32, -> bool);
native!(NPC_GetWeaponAccuracy, npc : struct NPC, weapon : i32, -> f32);
native!(NPC_SetWeaponReloadTime, npc : struct NPC, weapon : i32, time : i32, -> bool);
native!(NPC_GetWeaponReloadTime, npc : struct NPC, weapon : i32, -> i32);
native!(NPC_GetWeaponActualReloadTime, npc : struct NPC, weapon : i32, -> i32);
native!(NPC_SetWeaponShootTime, npc : struct NPC, weapon : i32, time : i32, -> bool);
native!(NPC_GetWeaponShootTime, npc : struct NPC, weapon : i32, -> i32);
native!(NPC_SetWeaponClipSize, npc : struct NPC, weapon : i32, size : i32, -> bool);
native!(NPC_GetWeaponClipSize, npc : struct NPC, weapon : i32, -> i32);
native!(NPC_GetWeaponActualClipSize, npc : struct NPC, weapon : i32, -> i32);
native!(
    NPC_EnterVehicle, npc : struct NPC, vehicle : struct Vehicle, seat_id : i32,
    move_type : i32, -> bool
);
native!(NPC_ExitVehicle, npc : struct NPC, -> bool);
native!(
    NPC_PutInVehicle, npc : struct NPC, vehicle : struct Vehicle, seat_id : i32, -> bool
);
native!(NPC_RemoveFromVehicle, npc : struct NPC, -> bool);
native!(NPC_GetVehicle, npc : struct NPC, -> struct Vehicle);
native!(NPC_GetVehicleID, npc : struct NPC, -> i32);
native!(NPC_GetEnteringVehicle, npc : struct NPC, -> struct Vehicle);
native!(NPC_GetEnteringVehicleID, npc : struct NPC, -> i32);
native!(NPC_GetVehicleSeat, npc : struct NPC, -> i32);
native!(NPC_GetEnteringVehicleSeat, npc : struct NPC, -> i32);
native!(NPC_IsEnteringVehicle, npc : struct NPC, -> bool);
native!(NPC_UseVehicleSiren, npc : struct NPC, use_siren : bool, -> bool);
native!(NPC_IsVehicleSirenUsed, npc : struct NPC, -> bool);
native!(NPC_SetVehicleHealth, npc : struct NPC, health : f32, -> bool);
native!(NPC_GetVehicleHealth, npc : struct NPC, -> f32);
native!(NPC_SetVehicleHydraThrusters, npc : struct NPC, direction : i32, -> bool);
native!(NPC_GetVehicleHydraThrusters, npc : struct NPC, -> i32);
native!(NPC_SetVehicleGearState, npc : struct NPC, gear_state : i32, -> bool);
native!(NPC_GetVehicleGearState, npc : struct NPC, -> i32);
native!(NPC_SetVehicleTrainSpeed, npc : struct NPC, speed : f32, -> bool);
native!(NPC_GetVehicleTrainSpeed, npc : struct NPC, -> f32);
native!(NPC_CreatePath, -> i32);
native!(NPC_DestroyPath, path_id : i32, -> bool);
native!(NPC_DestroyAllPath, -> bool);
native!(NPC_GetPathCount, -> i32);
native!(
    NPC_AddPointToPath, path_id : i32, x : f32, y : f32, z : f32, stop_range : f32, ->
    bool
);
native!(NPC_RemovePointFromPath, path_id : i32, point_index : i32, -> bool);
native!(NPC_ClearPath, path_id : i32, -> bool);
native!(NPC_GetPathPointCount, path_id : i32, -> i32);
native!(
    NPC_GetPathPoint, path_id : i32, point_index : i32, x : mut f32, y : mut f32, z : mut
    f32, stop_range : mut f32, -> bool
);
native!(NPC_GetCurrentPathPointIndex, npc : struct NPC, -> i32);
native!(NPC_IsValidPath, path_id : i32, -> bool);
native!(
    NPC_HasPathPointInRange, path_id : i32, x : f32, y : f32, z : f32, radius : f32, ->
    bool
);
native!(
    NPC_MoveByPath, npc : struct NPC, path_id : i32, move_type : i32, move_speed : f32,
    reverse : bool, -> bool
);
native!(NPC_ResetAnimation, npc : struct NPC, -> bool);
native!(
    NPC_SetAnimation, npc : struct NPC, animation_id : i32, delta : f32, is_loop : bool,
    lock_x : bool, lock_y : bool, freeze : bool, time : i32, -> bool
);
native!(
    NPC_GetAnimation, npc : struct NPC, animation_id : mut i32, delta : mut f32, is_loop
    : mut bool, lock_x : mut bool, lock_y : mut bool, freeze : mut bool, time : mut i32,
    -> bool
);
native!(
    NPC_ApplyAnimation, npc : struct NPC, animlib : str, animname : str, delta : f32,
    is_loop : bool, lock_x : bool, lock_y : bool, freeze : bool, time : i32, -> bool
);
native!(NPC_ClearAnimations, npc : struct NPC, -> bool);
native!(NPC_SetSpecialAction, npc : struct NPC, action : i32, -> bool);
native!(NPC_GetSpecialAction, npc : struct NPC, -> i32);
native!(
    NPC_StartPlayback, npc : struct NPC, record_name : str, auto_unload : bool,
    start_pos_x : f32, start_pos_y : f32, start_pos_z : f32, start_rot_x : f32,
    start_rot_y : f32, start_rot_z : f32, -> bool
);
native!(
    NPC_StartPlaybackEx, npc : struct NPC, record_id : i32, auto_unload : bool,
    start_pos_x : f32, start_pos_y : f32, start_pos_z : f32, start_rot_x : f32,
    start_rot_y : f32, start_rot_z : f32, -> bool
);
native!(NPC_StopPlayback, npc : struct NPC, -> bool);
native!(NPC_PausePlayback, npc : struct NPC, paused : bool, -> bool);
native!(NPC_IsPlayingPlayback, npc : struct NPC, -> bool);
native!(NPC_IsPlaybackPaused, npc : struct NPC, -> bool);
native!(NPC_LoadRecord, file_path : str, -> i32);
native!(NPC_UnloadRecord, record_id : i32, -> bool);
native!(NPC_IsValidRecord, record_id : i32, -> bool);
native!(NPC_GetRecordCount, -> i32);
native!(NPC_UnloadAllRecords, -> bool);
native!(NPC_OpenNode, node_id : i32, -> bool);
native!(NPC_CloseNode, node_id : i32, -> bool);
native!(NPC_IsNodeOpen, node_id : i32, -> bool);
native!(NPC_GetNodeType, node_id : i32, -> i32);
native!(NPC_SetNodePoint, node_id : i32, point_id : i32, -> bool);
native!(
    NPC_GetNodePointPosition, node_id : i32, x : mut f32, y : mut f32, z : mut f32, ->
    bool
);
native!(NPC_GetNodePointCount, node_id : i32, -> i32);
native!(
    NPC_GetNodeInfo, node_id : i32, vehicle_nodes : mut u32, ped_nodes : mut u32,
    navi_nodes : mut u32, -> bool
);
native!(
    NPC_PlayNode, npc : struct NPC, node_id : i32, move_type : i32, move_speed : f32,
    radius : f32, set_angle : bool, -> bool
);
native!(NPC_StopPlayingNode, npc : struct NPC, -> bool);
native!(NPC_PausePlayingNode, npc : struct NPC, -> bool);
native!(NPC_ResumePlayingNode, npc : struct NPC, -> bool);
native!(NPC_IsPlayingNodePaused, npc : struct NPC, -> bool);
native!(NPC_IsPlayingNode, npc : struct NPC, -> bool);
native!(NPC_ChangeNode, npc : struct NPC, node_id : i32, link_id : i32, -> i32);
native!(NPC_UpdateNodePoint, npc : struct NPC, point_id : i32, -> bool);
native!(NPC_SetSurfingOffset, npc : struct NPC, x : f32, y : f32, z : f32, -> bool);
native!(
    NPC_GetSurfingOffset, npc : struct NPC, x : mut f32, y : mut f32, z : mut f32, ->
    bool
);
native!(NPC_SetSurfingVehicle, npc : struct NPC, vehicle : struct Vehicle, -> bool);
native!(NPC_GetSurfingVehicle, npc : struct NPC, -> i32);
native!(NPC_SetSurfingObject, npc : struct NPC, object : struct Object, -> bool);
native!(NPC_GetSurfingObject, npc : struct NPC, -> i32);
native!(
    NPC_SetSurfingPlayerObject, npc : struct NPC, player : struct Player, object_id :
    i32, -> bool
);
native!(NPC_GetSurfingPlayerObject, npc : struct NPC, -> i32);
native!(NPC_ResetSurfingData, npc : struct NPC, -> bool);
#[doc(hidden)]
pub fn load_functions() {
    load_function!(NPC_Connect);
    load_function!(NPC_Create);
    load_function!(NPC_Destroy);
    load_function!(NPC_FromID);
    load_function!(NPC_GetID);
    load_function!(NPC_IsValid);
    load_function!(NPC_GetPlayer);
    load_function!(NPC_Spawn);
    load_function!(NPC_Respawn);
    load_function!(NPC_SetPos);
    load_function!(NPC_GetPos);
    load_function!(NPC_SetRot);
    load_function!(NPC_GetRot);
    load_function!(NPC_SetFacingAngle);
    load_function!(NPC_GetFacingAngle);
    load_function!(NPC_SetVirtualWorld);
    load_function!(NPC_GetVirtualWorld);
    load_function!(NPC_SetInterior);
    load_function!(NPC_GetInterior);
    load_function!(NPC_Move);
    load_function!(NPC_MoveToPlayer);
    load_function!(NPC_StopMove);
    load_function!(NPC_IsMoving);
    load_function!(NPC_SetSkin);
    load_function!(NPC_IsStreamedIn);
    load_function!(NPC_IsAnyStreamedIn);
    load_function!(NPC_GetAll);
    load_function!(NPC_SetHealth);
    load_function!(NPC_GetHealth);
    load_function!(NPC_SetArmour);
    load_function!(NPC_GetArmour);
    load_function!(NPC_IsDead);
    load_function!(NPC_SetInvulnerable);
    load_function!(NPC_IsInvulnerable);
    load_function!(NPC_SetWeapon);
    load_function!(NPC_GetWeapon);
    load_function!(NPC_SetAmmo);
    load_function!(NPC_GetAmmo);
    load_function!(NPC_SetAmmoInClip);
    load_function!(NPC_GetAmmoInClip);
    load_function!(NPC_EnableReloading);
    load_function!(NPC_IsReloadEnabled);
    load_function!(NPC_IsReloading);
    load_function!(NPC_EnableInfiniteAmmo);
    load_function!(NPC_IsInfiniteAmmoEnabled);
    load_function!(NPC_GetWeaponState);
    load_function!(NPC_SetKeys);
    load_function!(NPC_GetKeys);
    load_function!(NPC_SetWeaponSkillLevel);
    load_function!(NPC_GetWeaponSkillLevel);
    load_function!(NPC_MeleeAttack);
    load_function!(NPC_StopMeleeAttack);
    load_function!(NPC_IsMeleeAttacking);
    load_function!(NPC_SetFightingStyle);
    load_function!(NPC_GetFightingStyle);
    load_function!(NPC_Shoot);
    load_function!(NPC_IsShooting);
    load_function!(NPC_AimAt);
    load_function!(NPC_AimAtPlayer);
    load_function!(NPC_StopAim);
    load_function!(NPC_IsAiming);
    load_function!(NPC_IsAimingAtPlayer);
    load_function!(NPC_SetWeaponAccuracy);
    load_function!(NPC_GetWeaponAccuracy);
    load_function!(NPC_SetWeaponReloadTime);
    load_function!(NPC_GetWeaponReloadTime);
    load_function!(NPC_GetWeaponActualReloadTime);
    load_function!(NPC_SetWeaponShootTime);
    load_function!(NPC_GetWeaponShootTime);
    load_function!(NPC_SetWeaponClipSize);
    load_function!(NPC_GetWeaponClipSize);
    load_function!(NPC_GetWeaponActualClipSize);
    load_function!(NPC_EnterVehicle);
    load_function!(NPC_ExitVehicle);
    load_function!(NPC_PutInVehicle);
    load_function!(NPC_RemoveFromVehicle);
    load_function!(NPC_GetVehicle);
    load_function!(NPC_GetVehicleID);
    load_function!(NPC_GetEnteringVehicle);
    load_function!(NPC_GetEnteringVehicleID);
    load_function!(NPC_GetVehicleSeat);
    load_function!(NPC_GetEnteringVehicleSeat);
    load_function!(NPC_IsEnteringVehicle);
    load_function!(NPC_UseVehicleSiren);
    load_function!(NPC_IsVehicleSirenUsed);
    load_function!(NPC_SetVehicleHealth);
    load_function!(NPC_GetVehicleHealth);
    load_function!(NPC_SetVehicleHydraThrusters);
    load_function!(NPC_GetVehicleHydraThrusters);
    load_function!(NPC_SetVehicleGearState);
    load_function!(NPC_GetVehicleGearState);
    load_function!(NPC_SetVehicleTrainSpeed);
    load_function!(NPC_GetVehicleTrainSpeed);
    load_function!(NPC_CreatePath);
    load_function!(NPC_DestroyPath);
    load_function!(NPC_DestroyAllPath);
    load_function!(NPC_GetPathCount);
    load_function!(NPC_AddPointToPath);
    load_function!(NPC_RemovePointFromPath);
    load_function!(NPC_ClearPath);
    load_function!(NPC_GetPathPointCount);
    load_function!(NPC_GetPathPoint);
    load_function!(NPC_GetCurrentPathPointIndex);
    load_function!(NPC_IsValidPath);
    load_function!(NPC_HasPathPointInRange);
    load_function!(NPC_MoveByPath);
    load_function!(NPC_ResetAnimation);
    load_function!(NPC_SetAnimation);
    load_function!(NPC_GetAnimation);
    load_function!(NPC_ApplyAnimation);
    load_function!(NPC_ClearAnimations);
    load_function!(NPC_SetSpecialAction);
    load_function!(NPC_GetSpecialAction);
    load_function!(NPC_StartPlayback);
    load_function!(NPC_StartPlaybackEx);
    load_function!(NPC_StopPlayback);
    load_function!(NPC_PausePlayback);
    load_function!(NPC_IsPlayingPlayback);
    load_function!(NPC_IsPlaybackPaused);
    load_function!(NPC_LoadRecord);
    load_function!(NPC_UnloadRecord);
    load_function!(NPC_IsValidRecord);
    load_function!(NPC_GetRecordCount);
    load_function!(NPC_UnloadAllRecords);
    load_function!(NPC_OpenNode);
    load_function!(NPC_CloseNode);
    load_function!(NPC_IsNodeOpen);
    load_function!(NPC_GetNodeType);
    load_function!(NPC_SetNodePoint);
    load_function!(NPC_GetNodePointPosition);
    load_function!(NPC_GetNodePointCount);
    load_function!(NPC_GetNodeInfo);
    load_function!(NPC_PlayNode);
    load_function!(NPC_StopPlayingNode);
    load_function!(NPC_PausePlayingNode);
    load_function!(NPC_ResumePlayingNode);
    load_function!(NPC_IsPlayingNodePaused);
    load_function!(NPC_IsPlayingNode);
    load_function!(NPC_ChangeNode);
    load_function!(NPC_UpdateNodePoint);
    load_function!(NPC_SetSurfingOffset);
    load_function!(NPC_GetSurfingOffset);
    load_function!(NPC_SetSurfingVehicle);
    load_function!(NPC_GetSurfingVehicle);
    load_function!(NPC_SetSurfingObject);
    load_function!(NPC_GetSurfingObject);
    load_function!(NPC_SetSurfingPlayerObject);
    load_function!(NPC_GetSurfingPlayerObject);
    load_function!(NPC_ResetSurfingData);
}
