//! NPC Management — create and control server-side NPC bots.
//!
//! Provides a high-level Rust wrapper over open.mp's NPC C-API
//! for spawning, movement, combat, vehicles, animations, and playback.

pub mod events;
pub mod functions;

use crate::players::Player;
use crate::vehicles::Vehicle;
use std::os::raw::c_void;

pub use functions::load_functions;

/// Handle referencing an open.mp NPC entity.
#[derive(Clone, Copy)]
pub struct NPC {
    handle: *const c_void,
}

impl NPC {
    /// Wraps a raw open.mp NPC handle pointer.
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// Returns the underlying raw open.mp NPC handle pointer.
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    /// Connects a legacy scripted NPC bot to the server.
    ///
    /// `name` — display name shown on the scoreboard.  
    /// `script` — NPC recording/script file (`.rec`) to load.
    ///
    /// Returns `true` if the connection succeeded.
    #[must_use]
    pub fn connect(name: &str, script: &str) -> bool {
        functions::NPC_Connect(name, script)
    }

    /// Creates a new NPC on the server.
    ///
    /// `name` — display name of the NPC.
    /// `id` — output parameter populated with the assigned NPC ID.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let mut id = -1;
    /// if let Some(npc) = NPC::create("Guard_1", &mut id) {
    ///     npc.spawn();
    /// }
    /// ```
    #[must_use]
    pub fn create(name: &str, id: &mut i32) -> Option<Self> {
        functions::NPC_Create(name, id)
    }

    /// Destroys this NPC and frees its server slot.
    pub fn destroy(&self) -> bool {
        functions::NPC_Destroy(self)
    }

    /// Looks up an NPC handle by numeric ID.
    #[must_use]
    pub fn from_id(id: i32) -> Option<Self> {
        functions::NPC_FromID(id)
    }

    /// Returns this NPC's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::NPC_GetID(self)
    }

    /// Returns `true` if this NPC handle refers to an active NPC.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        functions::NPC_IsValid(self)
    }

    /// Returns the underlying [`Player`] handle associated with this NPC.
    #[must_use]
    pub fn get_player(&self) -> Option<Player> {
        functions::NPC_GetPlayer(self)
    }

    /// Spawns the NPC into the world.
    pub fn spawn(&self) -> bool {
        functions::NPC_Spawn(self)
    }

    /// Respawns the NPC.
    pub fn respawn(&self) -> bool {
        functions::NPC_Respawn(self)
    }

    /// Sets the NPC's world position `(x, y, z)`.
    pub fn set_pos(&self, x: f32, y: f32, z: f32) -> bool {
        functions::NPC_SetPos(self, x, y, z)
    }

    /// Reads the NPC's world position `(x, y, z)` into out-parameters.
    pub fn get_pos(&self, x: &mut f32, y: &mut f32, z: &mut f32) -> bool {
        functions::NPC_GetPos(self, x, y, z)
    }

    /// Sets the NPC's rotation `(rx, ry, rz)`.
    pub fn set_rot(&self, rx: f32, ry: f32, rz: f32) -> bool {
        functions::NPC_SetRot(self, rx, ry, rz)
    }

    /// Reads the NPC's rotation `(rx, ry, rz)` into out-parameters.
    pub fn get_rot(&self, rx: &mut f32, ry: &mut f32, rz: &mut f32) -> bool {
        functions::NPC_GetRot(self, rx, ry, rz)
    }

    /// Sets the NPC's facing angle in degrees.
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::NPC_SetFacingAngle(self, angle)
    }

    /// Returns the NPC's facing angle in degrees.
    pub fn get_facing_angle(&self, angle: &mut f32) -> bool {
        functions::NPC_GetFacingAngle(self, angle)
    }

    /// Sets the NPC's virtual world.
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::NPC_SetVirtualWorld(self, virtual_world)
    }

    /// Returns the NPC's virtual world.
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::NPC_GetVirtualWorld(self)
    }

    /// Sets the NPC's interior ID.
    pub fn set_interior(&self, interior: i32) -> bool {
        functions::NPC_SetInterior(self, interior)
    }

    /// Returns the NPC's interior ID.
    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::NPC_GetInterior(self)
    }

    /// Moves the NPC toward the target world position.
    pub fn move_to(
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

    /// Moves the NPC to follow a target player.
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

    /// Stops the NPC's current movement.
    pub fn stop_move(&self) -> bool {
        functions::NPC_StopMove(self)
    }

    /// Returns `true` if the NPC is currently moving.
    #[must_use]
    pub fn is_moving(&self) -> bool {
        functions::NPC_IsMoving(self)
    }

    /// Sets the NPC's character skin model ID.
    pub fn set_skin(&self, model: i32) -> bool {
        functions::NPC_SetSkin(self, model)
    }

    /// Returns `true` if this NPC is streamed in for `player`.
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::NPC_IsStreamedIn(self, player)
    }

    /// Returns `true` if this NPC is streamed in for any player.
    #[must_use]
    pub fn is_any_streamed_in(&self) -> bool {
        functions::NPC_IsAnyStreamedIn(self)
    }

    /// Collects all active NPC IDs on the server.
    pub fn get_all(npcs: &mut [i32]) -> i32 {
        if npcs.is_empty() {
            return 0;
        }
        let len = npcs.len() as i32;
        functions::NPC_GetAll(&mut npcs[0], len)
    }

    /// Sets the NPC's health.
    pub fn set_health(&self, health: f32) -> bool {
        functions::NPC_SetHealth(self, health)
    }

    /// Returns the NPC's current health.
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::NPC_GetHealth(self)
    }

    /// Sets the NPC's armour.
    pub fn set_armour(&self, armour: f32) -> bool {
        functions::NPC_SetArmour(self, armour)
    }

    /// Returns the NPC's current armour.
    #[must_use]
    pub fn get_armour(&self) -> f32 {
        functions::NPC_GetArmour(self)
    }

    /// Returns `true` if the NPC is dead.
    #[must_use]
    pub fn is_dead(&self) -> bool {
        functions::NPC_IsDead(self)
    }

    /// Enables or disables invulnerability for this NPC.
    pub fn set_invulnerable(&self, toggle: bool) -> bool {
        functions::NPC_SetInvulnerable(self, toggle)
    }

    /// Returns `true` if this NPC is invulnerable.
    #[must_use]
    pub fn is_invulnerable(&self) -> bool {
        functions::NPC_IsInvulnerable(self)
    }

    /// Sets the NPC's equipped weapon ID.
    pub fn set_weapon(&self, weapon: u8) -> bool {
        functions::NPC_SetWeapon(self, weapon)
    }

    /// Returns the NPC's equipped weapon ID.
    #[must_use]
    pub fn get_weapon(&self) -> u8 {
        functions::NPC_GetWeapon(self)
    }

    /// Sets the NPC's total ammo count.
    pub fn set_ammo(&self, ammo: i32) -> bool {
        functions::NPC_SetAmmo(self, ammo)
    }

    /// Returns the NPC's total ammo count.
    #[must_use]
    pub fn get_ammo(&self) -> i32 {
        functions::NPC_GetAmmo(self)
    }

    /// Sets the NPC's current clip ammo count.
    pub fn set_ammo_in_clip(&self, ammo: i32) -> bool {
        functions::NPC_SetAmmoInClip(self, ammo)
    }

    /// Returns the NPC's current clip ammo count.
    #[must_use]
    pub fn get_ammo_in_clip(&self) -> i32 {
        functions::NPC_GetAmmoInClip(self)
    }

    /// Enables or disables automatic weapon reloading.
    pub fn enable_reloading(&self, enable: bool) -> bool {
        functions::NPC_EnableReloading(self, enable)
    }

    /// Returns `true` if weapon reloading is enabled.
    #[must_use]
    pub fn is_reload_enabled(&self) -> bool {
        functions::NPC_IsReloadEnabled(self)
    }

    /// Returns `true` if the NPC is currently reloading.
    #[must_use]
    pub fn is_reloading(&self) -> bool {
        functions::NPC_IsReloading(self)
    }

    /// Enables or disables infinite ammo.
    pub fn enable_infinite_ammo(&self, enable: bool) -> bool {
        functions::NPC_EnableInfiniteAmmo(self, enable)
    }

    /// Returns `true` if infinite ammo is enabled.
    #[must_use]
    pub fn is_infinite_ammo_enabled(&self) -> bool {
        functions::NPC_IsInfiniteAmmoEnabled(self)
    }

    /// Returns the NPC's current weapon state.
    #[must_use]
    pub fn get_weapon_state(&self) -> i32 {
        functions::NPC_GetWeaponState(self)
    }

    /// Sets the NPC's simulated input key bitflags.
    pub fn set_keys(&self, up_and_down: u16, left_and_right: u16, keys: u16) -> bool {
        functions::NPC_SetKeys(self, up_and_down, left_and_right, keys)
    }

    /// Returns the NPC's simulated input key bitflags.
    pub fn get_keys(
        &self,
        up_and_down: &mut u16,
        left_and_right: &mut u16,
        keys: &mut u16,
    ) -> bool {
        functions::NPC_GetKeys(self, up_and_down, left_and_right, keys)
    }

    /// Sets the NPC's skill level for the specified weapon skill.
    pub fn set_weapon_skill_level(&self, skill: u8, level: i32) -> bool {
        functions::NPC_SetWeaponSkillLevel(self, skill, level)
    }

    /// Returns the NPC's skill level for the specified weapon skill.
    #[must_use]
    pub fn get_weapon_skill_level(&self, skill: i32) -> i32 {
        functions::NPC_GetWeaponSkillLevel(self, skill)
    }

    /// Starts a melee attack.
    pub fn melee_attack(&self, time: i32, secondary_attack: bool) -> bool {
        functions::NPC_MeleeAttack(self, time, secondary_attack)
    }

    /// Stops the active melee attack.
    pub fn stop_melee_attack(&self) -> bool {
        functions::NPC_StopMeleeAttack(self)
    }

    /// Returns `true` if the NPC is performing a melee attack.
    #[must_use]
    pub fn is_melee_attacking(&self) -> bool {
        functions::NPC_IsMeleeAttacking(self)
    }

    /// Sets the NPC's fighting style.
    pub fn set_fighting_style(&self, style: i32) -> bool {
        functions::NPC_SetFightingStyle(self, style)
    }

    /// Returns the NPC's fighting style.
    #[must_use]
    pub fn get_fighting_style(&self) -> i32 {
        functions::NPC_GetFightingStyle(self)
    }

    /// Commands the NPC to shoot using the provided parameters.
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

    /// Returns `true` if the NPC is currently shooting.
    #[must_use]
    pub fn is_shooting(&self) -> bool {
        functions::NPC_IsShooting(self)
    }

    /// Commands the NPC to aim at the given world position.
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

    /// Commands the NPC to aim at a target player.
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

    /// Stops the NPC from aiming.
    pub fn stop_aim(&self) -> bool {
        functions::NPC_StopAim(self)
    }

    /// Returns `true` if the NPC is currently aiming.
    #[must_use]
    pub fn is_aiming(&self) -> bool {
        functions::NPC_IsAiming(self)
    }

    /// Returns `true` if the NPC is aiming at `player`.
    #[must_use]
    pub fn is_aiming_at_player(&self, at_player: &Player) -> bool {
        functions::NPC_IsAimingAtPlayer(self, at_player)
    }

    /// Sets the NPC's weapon accuracy.
    pub fn set_weapon_accuracy(&self, weapon: i32, accuracy: f32) -> bool {
        functions::NPC_SetWeaponAccuracy(self, weapon, accuracy)
    }

    /// Returns the NPC's weapon accuracy.
    #[must_use]
    pub fn get_weapon_accuracy(&self, weapon: i32) -> f32 {
        functions::NPC_GetWeaponAccuracy(self, weapon)
    }

    /// Sets the NPC's weapon reload duration in milliseconds.
    pub fn set_weapon_reload_time(&self, weapon: i32, time: i32) -> bool {
        functions::NPC_SetWeaponReloadTime(self, weapon, time)
    }

    /// Returns the configured weapon reload duration in milliseconds.
    #[must_use]
    pub fn get_weapon_reload_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponReloadTime(self, weapon)
    }

    /// Stops active recording playback.
    #[must_use]
    pub fn get_weapon_actual_reload_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponActualReloadTime(self, weapon)
    }

    /// Sets the delay between shots in milliseconds.
    pub fn set_weapon_shoot_time(&self, weapon: i32, time: i32) -> bool {
        functions::NPC_SetWeaponShootTime(self, weapon, time)
    }

    /// Returns the delay between shots in milliseconds.
    #[must_use]
    pub fn get_weapon_shoot_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponShootTime(self, weapon)
    }

    /// Sets the custom clip size for the NPC's weapon.
    pub fn set_weapon_clip_size(&self, weapon: i32, size: i32) -> bool {
        functions::NPC_SetWeaponClipSize(self, weapon, size)
    }

    /// Returns the configured clip size.
    #[must_use]
    pub fn get_weapon_clip_size(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponClipSize(self, weapon)
    }

    /// Returns the effective clip size.
    #[must_use]
    pub fn get_weapon_actual_clip_size(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponActualClipSize(self, weapon)
    }

    /// Commands the NPC to walk to and enter a vehicle.
    pub fn enter_vehicle(&self, vehicle: &Vehicle, seat_id: i32, move_type: i32) -> bool {
        functions::NPC_EnterVehicle(self, vehicle, seat_id, move_type)
    }

    /// Commands the NPC to exit its current vehicle.
    pub fn exit_vehicle(&self) -> bool {
        functions::NPC_ExitVehicle(self)
    }

    /// Places the NPC directly into a vehicle seat.
    pub fn put_in_vehicle(&self, vehicle: &Vehicle, seat_id: i32) -> bool {
        functions::NPC_PutInVehicle(self, vehicle, seat_id)
    }

    /// Removes the NPC from its current vehicle immediately.
    pub fn remove_from_vehicle(&self) -> bool {
        functions::NPC_RemoveFromVehicle(self)
    }

    /// Returns the vehicle handle the NPC is currently inside.
    #[must_use]
    pub fn get_vehicle(&self) -> Option<Vehicle> {
        functions::NPC_GetVehicle(self)
    }

    /// Returns the vehicle ID the NPC is currently inside.
    #[must_use]
    pub fn get_vehicle_id(&self) -> i32 {
        functions::NPC_GetVehicleID(self)
    }

    /// Returns the vehicle handle the NPC is currently entering.
    #[must_use]
    pub fn get_entering_vehicle(&self) -> Option<Vehicle> {
        functions::NPC_GetEnteringVehicle(self)
    }

    /// Returns the vehicle ID the NPC is currently entering.
    #[must_use]
    pub fn get_entering_vehicle_id(&self) -> i32 {
        functions::NPC_GetEnteringVehicleID(self)
    }

    /// Returns the seat ID the NPC is currently occupying.
    #[must_use]
    pub fn get_vehicle_seat(&self) -> i32 {
        functions::NPC_GetVehicleSeat(self)
    }

    /// Returns the seat ID the NPC is currently entering.
    #[must_use]
    pub fn get_entering_vehicle_seat(&self) -> i32 {
        functions::NPC_GetEnteringVehicleSeat(self)
    }

    /// Returns `true` if the NPC is currently entering a vehicle.
    #[must_use]
    pub fn is_entering_vehicle(&self) -> bool {
        functions::NPC_IsEnteringVehicle(self)
    }

    /// Resets the NPC's animation to default idle.
    pub fn reset_animation(&self) -> bool {
        functions::NPC_ResetAnimation(self)
    }

    /// Applies an animation to the NPC by animation index.
    pub fn set_animation(
        &self,
        animation_id: i32,
        delta: f32,
        loop_anim: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
    ) -> bool {
        functions::NPC_SetAnimation(
            self,
            animation_id,
            delta,
            loop_anim,
            lock_x,
            lock_y,
            freeze,
            time,
        )
    }

    /// Returns the NPC's current animation metadata.
    pub fn get_animation(
        &self,
        animation_id: &mut i32,
        delta: &mut f32,
        loop_anim: &mut bool,
        lock_x: &mut bool,
        lock_y: &mut bool,
        freeze: &mut bool,
        time: &mut i32,
    ) -> bool {
        functions::NPC_GetAnimation(
            self,
            animation_id,
            delta,
            loop_anim,
            lock_x,
            lock_y,
            freeze,
            time,
        )
    }

    /// Plays an animation on the NPC by library and animation name.
    pub fn apply_animation(
        &self,
        animlib: &str,
        animname: &str,
        delta: f32,
        loop_anim: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
    ) -> bool {
        functions::NPC_ApplyAnimation(
            self, animlib, animname, delta, loop_anim, lock_x, lock_y, freeze, time,
        )
    }

    /// Clears all active animations on the NPC.
    pub fn clear_animations(&self) -> bool {
        functions::NPC_ClearAnimations(self)
    }

    /// Sets the NPC's special action.
    pub fn set_special_action(&self, action: i32) -> bool {
        functions::NPC_SetSpecialAction(self, action)
    }

    /// Returns the NPC's current special action.
    #[must_use]
    pub fn get_special_action(&self) -> i32 {
        functions::NPC_GetSpecialAction(self)
    }

    /// Starts playing back a `.rec` movement recording.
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

    /// Stops active recording playback.
    pub fn stop_playback(&self) -> bool {
        functions::NPC_StopPlayback(self)
    }

    /// Pauses or resumes active recording playback.
    pub fn pause_playback(&self, paused: bool) -> bool {
        functions::NPC_PausePlayback(self, paused)
    }

    /// Returns `true` if recording playback is active.
    #[must_use]
    pub fn is_playing_playback(&self) -> bool {
        functions::NPC_IsPlayingPlayback(self)
    }

    /// Returns `true` if recording playback is paused.
    #[must_use]
    pub fn is_playback_paused(&self) -> bool {
        functions::NPC_IsPlaybackPaused(self)
    }
}
