//! การอ้างอิงและจัดการข้อมูลตัวละครที่ควบคุมด้วยคอมพิวเตอร์ (NPC Management)
//!
//! โมดูลนี้รวบรวมฟังก์ชันทุกอย่างที่เกี่ยวข้องกับตัว NPC (Non-Player Character)
//! เช่น การสร้างบอทผ่านสคริปต์, จัดการเส้นทางเดิน, การขยับ, และดึงข้อมูลสถานะต่างๆ

pub mod events;
pub mod functions;

pub use functions::load_functions;

use crate::{objects::Object, players::Player, vehicles::Vehicle};
use std::os::raw::c_void;

/// โครงสร้างข้อมูลสำหรับอ้างอิงบอท (NPC) ภายในเซิร์ฟเวอร์
#[derive(Clone, Copy)]
pub struct NPC {
    handle: *const c_void,
}

impl NPC {
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn connect(name: &str, script: &str) -> bool {
        functions::NPC_Connect(name, script)
    }

    #[must_use]
    pub fn create(name: &str, id: &mut i32) -> Option<NPC> {
        functions::NPC_Create(name, id)
    }

    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::NPC_Destroy(self)
    }

    #[must_use]
    pub fn from_id(npcid: i32) -> Option<NPC> {
        functions::NPC_FromID(npcid)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::NPC_GetID(self)
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        functions::NPC_IsValid(self)
    }

    #[must_use]
    pub fn get_player(&self) -> Option<Player> {
        functions::NPC_GetPlayer(self)
    }

    #[must_use]
    pub fn spawn(&self) -> bool {
        functions::NPC_Spawn(self)
    }

    #[must_use]
    pub fn respawn(&self) -> bool {
        functions::NPC_Respawn(self)
    }

    #[must_use]
    pub fn set_pos(&self, x: f32, y: f32, z: f32) -> bool {
        functions::NPC_SetPos(self, x, y, z)
    }

    #[must_use]
    pub fn get_pos(&self, x: &mut f32, y: &mut f32, z: &mut f32) -> bool {
        functions::NPC_GetPos(self, x, y, z)
    }

    #[must_use]
    pub fn set_rot(&self, rx: f32, ry: f32, rz: f32) -> bool {
        functions::NPC_SetRot(self, rx, ry, rz)
    }

    #[must_use]
    pub fn get_rot(&self, rx: &mut f32, ry: &mut f32, rz: &mut f32) -> bool {
        functions::NPC_GetRot(self, rx, ry, rz)
    }

    #[must_use]
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::NPC_SetFacingAngle(self, angle)
    }

    #[must_use]
    pub fn get_facing_angle(&self, angle: &mut f32) -> bool {
        functions::NPC_GetFacingAngle(self, angle)
    }

    #[must_use]
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::NPC_SetVirtualWorld(self, virtual_world)
    }

    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::NPC_GetVirtualWorld(self)
    }

    #[must_use]
    pub fn set_interior(&self, interior: i32) -> bool {
        functions::NPC_SetInterior(self, interior)
    }

    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::NPC_GetInterior(self)
    }

    #[must_use]
    pub fn r#move(
        &self,
        x: f32,
        y: f32,
        z: f32,
        move_type: i32,
        move_speed: f32,
        stop_range: f32,
    ) -> bool {
        functions::NPC_Move(self, x, y, z, move_type, move_speed, stop_range)
    }

    #[must_use]
    pub fn move_to_player(
        &self,
        player: &Player,
        move_type: i32,
        move_speed: f32,
        stop_range: f32,
        pos_check_update_delay: i32,
        auto_restart: bool,
    ) -> bool {
        functions::NPC_MoveToPlayer(
            self,
            player,
            move_type,
            move_speed,
            stop_range,
            pos_check_update_delay,
            auto_restart,
        )
    }

    #[must_use]
    pub fn stop_move(&self) -> bool {
        functions::NPC_StopMove(self)
    }

    #[must_use]
    pub fn is_moving(&self) -> bool {
        functions::NPC_IsMoving(self)
    }

    #[must_use]
    pub fn set_skin(&self, model: i32) -> bool {
        functions::NPC_SetSkin(self, model)
    }

    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::NPC_IsStreamedIn(self, player)
    }

    #[must_use]
    pub fn is_any_streamed_in(&self) -> bool {
        functions::NPC_IsAnyStreamedIn(self)
    }

    #[must_use]
    pub fn get_all(npcs_arr: &mut i32, max_np_cs: i32) -> i32 {
        functions::NPC_GetAll(npcs_arr, max_np_cs)
    }

    #[must_use]
    pub fn set_health(&self, health: f32) -> bool {
        functions::NPC_SetHealth(self, health)
    }

    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::NPC_GetHealth(self)
    }

    #[must_use]
    pub fn set_armour(&self, armour: f32) -> bool {
        functions::NPC_SetArmour(self, armour)
    }

    #[must_use]
    pub fn get_armour(&self) -> f32 {
        functions::NPC_GetArmour(self)
    }

    #[must_use]
    pub fn is_dead(&self) -> bool {
        functions::NPC_IsDead(self)
    }

    #[must_use]
    pub fn set_invulnerable(&self, toggle: bool) -> bool {
        functions::NPC_SetInvulnerable(self, toggle)
    }

    #[must_use]
    pub fn is_invulnerable(&self) -> bool {
        functions::NPC_IsInvulnerable(self)
    }

    #[must_use]
    pub fn set_weapon(&self, weapon: u8) -> bool {
        functions::NPC_SetWeapon(self, weapon)
    }

    #[must_use]
    pub fn get_weapon(&self) -> u8 {
        functions::NPC_GetWeapon(self)
    }

    #[must_use]
    pub fn set_ammo(&self, ammo: i32) -> bool {
        functions::NPC_SetAmmo(self, ammo)
    }

    #[must_use]
    pub fn get_ammo(&self) -> i32 {
        functions::NPC_GetAmmo(self)
    }

    #[must_use]
    pub fn set_ammo_in_clip(&self, ammo: i32) -> bool {
        functions::NPC_SetAmmoInClip(self, ammo)
    }

    #[must_use]
    pub fn get_ammo_in_clip(&self) -> i32 {
        functions::NPC_GetAmmoInClip(self)
    }

    #[must_use]
    pub fn enable_reloading(&self, enable: bool) -> bool {
        functions::NPC_EnableReloading(self, enable)
    }

    #[must_use]
    pub fn is_reload_enabled(&self) -> bool {
        functions::NPC_IsReloadEnabled(self)
    }

    #[must_use]
    pub fn is_reloading(&self) -> bool {
        functions::NPC_IsReloading(self)
    }

    #[must_use]
    pub fn enable_infinite_ammo(&self, enable: bool) -> bool {
        functions::NPC_EnableInfiniteAmmo(self, enable)
    }

    #[must_use]
    pub fn is_infinite_ammo_enabled(&self) -> bool {
        functions::NPC_IsInfiniteAmmoEnabled(self)
    }

    #[must_use]
    pub fn get_weapon_state(&self) -> i32 {
        functions::NPC_GetWeaponState(self)
    }

    #[must_use]
    pub fn set_keys(&self, up_and_down: u16, left_and_right: u16, keys: u16) -> bool {
        functions::NPC_SetKeys(self, up_and_down, left_and_right, keys)
    }

    #[must_use]
    pub fn get_keys(
        &self,
        up_and_down: &mut u16,
        left_and_right: &mut u16,
        keys: &mut u16,
    ) -> bool {
        functions::NPC_GetKeys(self, up_and_down, left_and_right, keys)
    }

    #[must_use]
    pub fn set_weapon_skill_level(&self, skill: u8, level: i32) -> bool {
        functions::NPC_SetWeaponSkillLevel(self, skill, level)
    }

    #[must_use]
    pub fn get_weapon_skill_level(&self, skill: i32) -> i32 {
        functions::NPC_GetWeaponSkillLevel(self, skill)
    }

    #[must_use]
    pub fn melee_attack(&self, time: i32, secondary_attack: bool) -> bool {
        functions::NPC_MeleeAttack(self, time, secondary_attack)
    }

    #[must_use]
    pub fn stop_melee_attack(&self) -> bool {
        functions::NPC_StopMeleeAttack(self)
    }

    #[must_use]
    pub fn is_melee_attacking(&self) -> bool {
        functions::NPC_IsMeleeAttacking(self)
    }

    #[must_use]
    pub fn set_fighting_style(&self, style: i32) -> bool {
        functions::NPC_SetFightingStyle(self, style)
    }

    #[must_use]
    pub fn get_fighting_style(&self) -> i32 {
        functions::NPC_GetFightingStyle(self)
    }

    #[must_use]
    pub fn shoot(
        &self,
        weapon: u8,
        hit_id: i32,
        hit_type: i32,
        end_x: f32,
        end_y: f32,
        end_z: f32,
        offset_x: f32,
        offset_y: f32,
        offset_z: f32,
        is_hit: bool,
        check_in_between_flags: u8,
    ) -> bool {
        functions::NPC_Shoot(
            self,
            weapon,
            hit_id,
            hit_type,
            end_x,
            end_y,
            end_z,
            offset_x,
            offset_y,
            offset_z,
            is_hit,
            check_in_between_flags,
        )
    }

    #[must_use]
    pub fn is_shooting(&self) -> bool {
        functions::NPC_IsShooting(self)
    }

    #[must_use]
    pub fn aim_at(
        &self,
        x: f32,
        y: f32,
        z: f32,
        shoot: bool,
        shoot_delay: i32,
        update_angle: bool,
        offset_from_x: f32,
        offset_from_y: f32,
        offset_from_z: f32,
        check_in_between_flags: u8,
    ) -> bool {
        functions::NPC_AimAt(
            self,
            x,
            y,
            z,
            shoot,
            shoot_delay,
            update_angle,
            offset_from_x,
            offset_from_y,
            offset_from_z,
            check_in_between_flags,
        )
    }

    #[must_use]
    pub fn aim_at_player(
        &self,
        at_player: &Player,
        shoot: bool,
        shoot_delay: i32,
        update_angle: bool,
        offset_x: f32,
        offset_y: f32,
        offset_z: f32,
        offset_from_x: f32,
        offset_from_y: f32,
        offset_from_z: f32,
        check_in_between_flags: u8,
    ) -> bool {
        functions::NPC_AimAtPlayer(
            self,
            at_player,
            shoot,
            shoot_delay,
            update_angle,
            offset_x,
            offset_y,
            offset_z,
            offset_from_x,
            offset_from_y,
            offset_from_z,
            check_in_between_flags,
        )
    }

    #[must_use]
    pub fn stop_aim(&self) -> bool {
        functions::NPC_StopAim(self)
    }

    #[must_use]
    pub fn is_aiming(&self) -> bool {
        functions::NPC_IsAiming(self)
    }

    #[must_use]
    pub fn is_aiming_at_player(&self, at_player: &Player) -> bool {
        functions::NPC_IsAimingAtPlayer(self, at_player)
    }

    #[must_use]
    pub fn set_weapon_accuracy(&self, weapon: i32, accuracy: f32) -> bool {
        functions::NPC_SetWeaponAccuracy(self, weapon, accuracy)
    }

    #[must_use]
    pub fn get_weapon_accuracy(&self, weapon: i32) -> f32 {
        functions::NPC_GetWeaponAccuracy(self, weapon)
    }

    #[must_use]
    pub fn set_weapon_reload_time(&self, weapon: i32, time: i32) -> bool {
        functions::NPC_SetWeaponReloadTime(self, weapon, time)
    }

    #[must_use]
    pub fn get_weapon_reload_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponReloadTime(self, weapon)
    }

    #[must_use]
    pub fn get_weapon_actual_reload_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponActualReloadTime(self, weapon)
    }

    #[must_use]
    pub fn set_weapon_shoot_time(&self, weapon: i32, time: i32) -> bool {
        functions::NPC_SetWeaponShootTime(self, weapon, time)
    }

    #[must_use]
    pub fn get_weapon_shoot_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponShootTime(self, weapon)
    }

    #[must_use]
    pub fn set_weapon_clip_size(&self, weapon: i32, size: i32) -> bool {
        functions::NPC_SetWeaponClipSize(self, weapon, size)
    }

    #[must_use]
    pub fn get_weapon_clip_size(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponClipSize(self, weapon)
    }

    #[must_use]
    pub fn get_weapon_actual_clip_size(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponActualClipSize(self, weapon)
    }

    #[must_use]
    pub fn enter_vehicle(&self, vehicle: &Vehicle, seat_id: i32, move_type: i32) -> bool {
        functions::NPC_EnterVehicle(self, vehicle, seat_id, move_type)
    }

    #[must_use]
    pub fn exit_vehicle(&self) -> bool {
        functions::NPC_ExitVehicle(self)
    }

    #[must_use]
    pub fn put_in_vehicle(&self, vehicle: &Vehicle, seat_id: i32) -> bool {
        functions::NPC_PutInVehicle(self, vehicle, seat_id)
    }

    #[must_use]
    pub fn remove_from_vehicle(&self) -> bool {
        functions::NPC_RemoveFromVehicle(self)
    }

    #[must_use]
    pub fn get_vehicle(&self) -> Option<Vehicle> {
        functions::NPC_GetVehicle(self)
    }

    #[must_use]
    pub fn get_vehicle_id(&self) -> i32 {
        functions::NPC_GetVehicleID(self)
    }

    #[must_use]
    pub fn get_entering_vehicle(&self) -> Option<Vehicle> {
        functions::NPC_GetEnteringVehicle(self)
    }

    #[must_use]
    pub fn get_entering_vehicle_id(&self) -> i32 {
        functions::NPC_GetEnteringVehicleID(self)
    }

    #[must_use]
    pub fn get_vehicle_seat(&self) -> i32 {
        functions::NPC_GetVehicleSeat(self)
    }

    #[must_use]
    pub fn get_entering_vehicle_seat(&self) -> i32 {
        functions::NPC_GetEnteringVehicleSeat(self)
    }

    #[must_use]
    pub fn is_entering_vehicle(&self) -> bool {
        functions::NPC_IsEnteringVehicle(self)
    }

    #[must_use]
    pub fn use_vehicle_siren(&self, use_siren: bool) -> bool {
        functions::NPC_UseVehicleSiren(self, use_siren)
    }

    #[must_use]
    pub fn is_vehicle_siren_used(&self) -> bool {
        functions::NPC_IsVehicleSirenUsed(self)
    }

    #[must_use]
    pub fn set_vehicle_health(&self, health: f32) -> bool {
        functions::NPC_SetVehicleHealth(self, health)
    }

    #[must_use]
    pub fn get_vehicle_health(&self) -> f32 {
        functions::NPC_GetVehicleHealth(self)
    }

    #[must_use]
    pub fn set_vehicle_hydra_thrusters(&self, direction: i32) -> bool {
        functions::NPC_SetVehicleHydraThrusters(self, direction)
    }

    #[must_use]
    pub fn get_vehicle_hydra_thrusters(&self) -> i32 {
        functions::NPC_GetVehicleHydraThrusters(self)
    }

    #[must_use]
    pub fn set_vehicle_gear_state(&self, gear_state: i32) -> bool {
        functions::NPC_SetVehicleGearState(self, gear_state)
    }

    #[must_use]
    pub fn get_vehicle_gear_state(&self) -> i32 {
        functions::NPC_GetVehicleGearState(self)
    }

    #[must_use]
    pub fn set_vehicle_train_speed(&self, speed: f32) -> bool {
        functions::NPC_SetVehicleTrainSpeed(self, speed)
    }

    #[must_use]
    pub fn get_vehicle_train_speed(&self) -> f32 {
        functions::NPC_GetVehicleTrainSpeed(self)
    }

    #[must_use]
    pub fn get_current_path_point_index(&self) -> i32 {
        functions::NPC_GetCurrentPathPointIndex(self)
    }

    #[must_use]
    pub fn move_by_path(
        &self,
        path_id: i32,
        move_type: i32,
        move_speed: f32,
        reverse: bool,
    ) -> bool {
        functions::NPC_MoveByPath(self, path_id, move_type, move_speed, reverse)
    }

    #[must_use]
    pub fn reset_animation(&self) -> bool {
        functions::NPC_ResetAnimation(self)
    }

    #[must_use]
    pub fn set_animation(
        &self,
        animation_id: i32,
        delta: f32,
        is_loop: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
    ) -> bool {
        functions::NPC_SetAnimation(
            self,
            animation_id,
            delta,
            is_loop,
            lock_x,
            lock_y,
            freeze,
            time,
        )
    }

    #[must_use]
    pub fn get_animation(
        &self,
        animation_id: &mut i32,
        delta: &mut f32,
        is_loop: &mut bool,
        lock_x: &mut bool,
        lock_y: &mut bool,
        freeze: &mut bool,
        time: &mut i32,
    ) -> bool {
        functions::NPC_GetAnimation(
            self,
            animation_id,
            delta,
            is_loop,
            lock_x,
            lock_y,
            freeze,
            time,
        )
    }

    #[must_use]
    pub fn apply_animation(
        &self,
        animlib: &str,
        animname: &str,
        delta: f32,
        is_loop: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
    ) -> bool {
        functions::NPC_ApplyAnimation(
            self, animlib, animname, delta, is_loop, lock_x, lock_y, freeze, time,
        )
    }

    #[must_use]
    pub fn clear_animations(&self) -> bool {
        functions::NPC_ClearAnimations(self)
    }

    #[must_use]
    pub fn set_special_action(&self, action: i32) -> bool {
        functions::NPC_SetSpecialAction(self, action)
    }

    #[must_use]
    pub fn get_special_action(&self) -> i32 {
        functions::NPC_GetSpecialAction(self)
    }

    #[must_use]
    pub fn start_playback(
        &self,
        record_name: &str,
        auto_unload: bool,
        start_pos_x: f32,
        start_pos_y: f32,
        start_pos_z: f32,
        start_rot_x: f32,
        start_rot_y: f32,
        start_rot_z: f32,
    ) -> bool {
        functions::NPC_StartPlayback(
            self,
            record_name,
            auto_unload,
            start_pos_x,
            start_pos_y,
            start_pos_z,
            start_rot_x,
            start_rot_y,
            start_rot_z,
        )
    }

    #[must_use]
    pub fn start_playback_ex(
        &self,
        record_id: i32,
        auto_unload: bool,
        start_pos_x: f32,
        start_pos_y: f32,
        start_pos_z: f32,
        start_rot_x: f32,
        start_rot_y: f32,
        start_rot_z: f32,
    ) -> bool {
        functions::NPC_StartPlaybackEx(
            self,
            record_id,
            auto_unload,
            start_pos_x,
            start_pos_y,
            start_pos_z,
            start_rot_x,
            start_rot_y,
            start_rot_z,
        )
    }

    #[must_use]
    pub fn stop_playback(&self) -> bool {
        functions::NPC_StopPlayback(self)
    }

    #[must_use]
    pub fn pause_playback(&self, paused: bool) -> bool {
        functions::NPC_PausePlayback(self, paused)
    }

    #[must_use]
    pub fn is_playing_playback(&self) -> bool {
        functions::NPC_IsPlayingPlayback(self)
    }

    #[must_use]
    pub fn is_playback_paused(&self) -> bool {
        functions::NPC_IsPlaybackPaused(self)
    }

    #[must_use]
    pub fn play_node(
        &self,
        node_id: i32,
        move_type: i32,
        move_speed: f32,
        radius: f32,
        set_angle: bool,
    ) -> bool {
        functions::NPC_PlayNode(self, node_id, move_type, move_speed, radius, set_angle)
    }

    #[must_use]
    pub fn stop_playing_node(&self) -> bool {
        functions::NPC_StopPlayingNode(self)
    }

    #[must_use]
    pub fn pause_playing_node(&self) -> bool {
        functions::NPC_PausePlayingNode(self)
    }

    #[must_use]
    pub fn resume_playing_node(&self) -> bool {
        functions::NPC_ResumePlayingNode(self)
    }

    #[must_use]
    pub fn is_playing_node_paused(&self) -> bool {
        functions::NPC_IsPlayingNodePaused(self)
    }

    #[must_use]
    pub fn is_playing_node(&self) -> bool {
        functions::NPC_IsPlayingNode(self)
    }

    #[must_use]
    pub fn change_node(&self, node_id: i32, link_id: i32) -> i32 {
        functions::NPC_ChangeNode(self, node_id, link_id)
    }

    #[must_use]
    pub fn update_node_point(&self, point_id: i32) -> bool {
        functions::NPC_UpdateNodePoint(self, point_id)
    }

    #[must_use]
    pub fn set_surfing_offset(&self, x: f32, y: f32, z: f32) -> bool {
        functions::NPC_SetSurfingOffset(self, x, y, z)
    }

    #[must_use]
    pub fn get_surfing_offset(&self, x: &mut f32, y: &mut f32, z: &mut f32) -> bool {
        functions::NPC_GetSurfingOffset(self, x, y, z)
    }

    #[must_use]
    pub fn set_surfing_vehicle(&self, vehicle: &Vehicle) -> bool {
        functions::NPC_SetSurfingVehicle(self, vehicle)
    }

    #[must_use]
    pub fn get_surfing_vehicle(&self) -> i32 {
        functions::NPC_GetSurfingVehicle(self)
    }

    #[must_use]
    pub fn set_surfing_object(&self, object: &Object) -> bool {
        functions::NPC_SetSurfingObject(self, object)
    }

    #[must_use]
    pub fn get_surfing_object(&self) -> i32 {
        functions::NPC_GetSurfingObject(self)
    }

    #[must_use]
    pub fn set_surfing_player_object(&self, player: &Player, object_id: i32) -> bool {
        functions::NPC_SetSurfingPlayerObject(self, player, object_id)
    }

    #[must_use]
    pub fn get_surfing_player_object(&self) -> i32 {
        functions::NPC_GetSurfingPlayerObject(self)
    }

    #[must_use]
    pub fn reset_surfing_data(&self) -> bool {
        functions::NPC_ResetSurfingData(self)
    }
}
