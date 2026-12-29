//! Player Management — safe wrapper for open.mp player handles.
//!
//! Covers core player state (name, health, weapons, camera, movement),
//! gameplay modes (spectate, checkpoints, dialogs, textdraws), and
//! per-player entities (objects, 3D text labels, attachments).
pub mod events;
pub mod functions;
pub mod types;
pub use types::*;

use super::{
    checkpoints::{self, PlayerCheckPointData, PlayerRaceCheckPointData, RaceCheckpointType},
    menus::Menu,
    textlabels::{self, PlayerTextLabel},
};

use crate::{
    actors::Actor,
    classes::PlayerClass,
    dialogs::{self, DialogStyle},
    models,
    objects::{self, Object, ObjectAttachmentSlotData, PlayerObject},
    runtime::queue_api_call,
    textdraws::{self, PlayerTextDraw},
    types::{
        animationdata::AnimationData,
        colour::Colour,
        vector::{Vector2, Vector3, Vector4},
    },
    vehicles::Vehicle,
};

// Buffer size constants for C-API string output functions.
/// Maximum player name length (per open.mp C-API).
pub const MAX_PLAYER_NAME: usize = 24;
/// Maximum GPCI serial length (40 hex chars + NUL).
pub const GPCI_LEN: usize = 64;
/// Maximum IPv4 address string length (`"255.255.255.255"` + NUL).
pub const MAX_IP_LEN: usize = 16;
/// Maximum `IP:Port` string length (`"255.255.255.255:65535"` + NUL).
pub const MAX_IP_PORT_LEN: usize = 22;
/// Maximum client version string length.
pub const MAX_VERSION_LEN: usize = 24;
/// Maximum network statistics output buffer length.
pub const MAX_NET_STATS_LEN: usize = 400;

pub use functions::load_functions;
use std::os::raw::c_void;

/// Handle referencing a connected open.mp player (or NPC).
#[derive(Clone, Copy)]
pub struct Player {
    handle: *const c_void,
}

impl std::fmt::Debug for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.handle.is_null() {
            write!(f, "Player(invalid)")
        } else {
            write!(f, "Player(id={})", functions::Player_GetID(self))
        }
    }
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl Player {
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    /// Returns `true` if this player handle is non-null.
    /// Always check validity before invoking methods on untrusted handles.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.handle.is_null()
    }

    /// Sends a coloured chat message to this player.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use omprs_ecs::types::colour::Colour;
    ///
    /// let _ = player.send_client_message(Colour::from_rgba(0x00FF00FF), "Welcome!");
    /// ```
    #[must_use]
    pub fn send_client_message(&self, colour: Colour, message: &str) -> bool {
        functions::Player_SendClientMessage(self, colour.rgba(), message)
    }

    // #[must_use]
    // /// Sends a raw RakNet packet byte slice to this player.
    // pub fn send_packet(&self, data: &[u8], channel: i32, broadcast: bool) -> bool {
    //     functions::Player_SendPacket(
    //         self,
    //         data.as_ptr() as usize,
    //         data.len() as i32,
    //         channel,
    //         broadcast,
    //     )
    // }

    // #[must_use]
    // /// Sends a raw RakNet RPC byte slice to this player.
    // pub fn send_rpc(&self, id: i32, data: &[u8], channel: i32, broadcast: bool) -> bool {
    //     functions::Player_SendRPC(
    //         self,
    //         id,
    //         data.as_ptr() as usize,
    //         data.len() as i32,
    //         channel,
    //         broadcast,
    //     )
    // }

    /// Returns the player's current name.
    #[must_use]
    pub fn get_name(&self) -> String {
        let mut name = String::new();
        functions::Player_GetName(self, &mut name, MAX_PLAYER_NAME);
        name
    }

    /// Sets the player's camera position.
    #[must_use]
    pub fn set_camera_pos(&self, pos: Vector3) -> bool {
        functions::Player_SetCameraPos(self, pos.x, pos.y, pos.z)
    }

    /// Sets the player's drunk level (affects camera wobble and handling).
    #[must_use]
    pub fn set_drunk_level(&self, level: i32) -> bool {
        functions::Player_SetDrunkLevel(self, level)
    }

    /// Sets the player's interior ID.
    pub fn set_interior(&self, interior_id: i32) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetInterior(&player, interior_id);
        }));
    }

    /// Sets the player's wanted level (0–6 stars).
    #[must_use]
    pub fn set_wanted_level(&self, level: i32) -> bool {
        functions::Player_SetWantedLevel(self, level)
    }

    /// Sets the weather ID visible only to this player.
    #[must_use]
    pub fn set_weather(&self, weatherid: i32) -> bool {
        functions::Player_SetWeather(self, weatherid)
    }

    /// Returns the player's current weather ID.
    #[must_use]
    pub fn get_weather(&self) -> i32 {
        functions::Player_GetWeather(self)
    }

    /// Sets the player's character skin ID.
    #[must_use]
    pub fn set_skin(&self, skinid: i32) -> bool {
        functions::Player_SetSkin(self, skinid)
    }

    /// Sets the shop name loaded for the player (e.g. Ammu-Nation).
    #[must_use]
    pub fn set_shop_name(&self, shopname: &str) -> bool {
        functions::Player_SetShopName(self, shopname)
    }

    /// Adds (or subtracts) cash from the player.
    #[must_use]
    pub fn give_money(&self, amount: i32) -> bool {
        functions::Player_GiveMoney(self, amount)
    }

    /// Points the player's camera at the given world coordinates.
    #[must_use]
    pub fn set_camera_look_at(&self, pos: Vector3, cut: PlayerCameraCutType) -> bool {
        functions::Player_SetCameraLookAt(self, pos.x, pos.y, pos.z, cut as i32)
    }

    /// Resets the player's camera back behind their character.
    #[must_use]
    pub fn set_camera_behind_player(&self) -> bool {
        functions::Player_SetCameraBehind(self)
    }

    /// Creates an explosion visible only to this player.
    #[must_use]
    pub fn create_explosion(&self, pos: Vector3, explosion_type: i32, radius: f32) -> bool {
        functions::Player_CreateExplosion(self, pos.x, pos.y, pos.z, explosion_type, radius)
    }

    /// Plays an audio stream URL for this player.
    #[must_use]
    pub fn play_audio_stream(&self, url: &str, pos: Vector3, distance: f32, use_pos: bool) -> bool {
        functions::Player_PlayAudioStream(self, url, pos.x, pos.y, pos.z, distance, use_pos)
    }

    /// Stops the active audio stream for this player.
    #[must_use]
    pub fn stop_audio_stream(&self) -> bool {
        functions::Player_StopAudioStream(self)
    }

    /// Adds a death/killfeed entry visible to this player.
    #[must_use]
    pub fn send_death_message(
        &self,
        killer: &Player,
        killee: &Player,
        weapon: PlayerWeapon,
    ) -> bool {
        functions::Player_SendDeathMessage(self, killer, killee, weapon as i32)
    }

    /// Enables or disables cinematic widescreen borders.
    #[must_use]
    pub fn toggle_widescreen(&self, enable: bool) -> bool {
        functions::Player_ToggleWidescreen(self, enable)
    }

    /// Returns `true` if widescreen mode is enabled.
    #[must_use]
    pub fn is_widescreen_toggled(&self) -> bool {
        functions::Player_IsWidescreenToggled(self)
    }

    /// Sets the player's health.
    pub fn set_health(&self, health: f32) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetHealth(&player, health);
        }));
    }

    /// Returns the player's current health.
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::Player_GetHealth(self)
    }

    /// Sets the player's armour.
    #[must_use]
    pub fn set_armour(&self, armour: f32) -> bool {
        functions::Player_SetArmor(self, armour)
    }

    /// Returns the player's current armour.
    #[must_use]
    pub fn get_armour(&self) -> f32 {
        functions::Player_GetArmor(self)
    }

    /// Sets the player's team ID.
    #[must_use]
    pub fn set_team(&self, teamid: i32) -> bool {
        functions::Player_SetTeam(self, teamid)
    }

    /// Returns the player's team ID.
    #[must_use]
    pub fn get_team(&self) -> i32 {
        functions::Player_GetTeam(self)
    }

    /// Sets the player's scoreboard score.
    #[must_use]
    pub fn set_score(&self, score: i32) -> bool {
        functions::Player_SetScore(self, score)
    }

    /// Returns the player's scoreboard score.
    #[must_use]
    pub fn get_score(&self) -> i32 {
        functions::Player_GetScore(self)
    }

    /// Returns the player's current skin ID.
    #[must_use]
    pub fn get_skin(&self) -> i32 {
        functions::Player_GetSkin(self)
    }

    /// Sets the player's nametag and radar marker colour.
    #[must_use]
    pub fn set_color(&self, colour: Colour) -> bool {
        functions::Player_SetColor(self, colour.rgba())
    }

    /// Returns the player's current nametag/marker colour.
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::Player_GetColor(self))
    }

    /// Returns the player's default colour.
    #[must_use]
    pub fn get_default_colour(&self) -> Colour {
        Colour::from_rgba(functions::Player_GetDefaultColor(self))
    }

    /// Returns the player's current drunk level.
    #[must_use]
    pub fn get_drunk_level(&self) -> i32 {
        functions::Player_GetDrunkLevel(self)
    }

    /// Gives a weapon with the specified ammo count to the player.
    #[must_use]
    pub fn give_weapon(&self, data: WeaponSlotData) -> bool {
        functions::Player_GiveWeapon(self, data.id as i32, data.ammo as i32)
    }

    /// Removes a specific weapon from the player.
    #[must_use]
    pub fn remove_weapon(&self, weaponid: u8) -> bool {
        functions::Player_RemoveWeapon(self, i32::from(weaponid))
    }

    /// Returns the player's current cash balance.
    #[must_use]
    pub fn get_money(&self) -> i32 {
        functions::Player_GetMoney(self)
    }

    /// Resets the player's cash to zero.
    #[must_use]
    pub fn reset_money(&self) -> bool {
        functions::Player_ResetMoney(self)
    }

    /// Changes the player's in-game name.
    #[must_use]
    pub fn set_name(&self, name: &str) -> PlayerNameStatus {
        PlayerNameStatus::from(functions::Player_SetName(self, name))
    }

    /// Returns the player's current state (on-foot, driver, spawned, etc.).
    #[must_use]
    pub fn get_state(&self) -> PlayerState {
        PlayerState::from(functions::Player_GetState(self))
    }

    /// Returns the player's current ping in milliseconds.
    #[must_use]
    pub fn get_ping(&self) -> i32 {
        functions::Player_GetPing(self)
    }

    /// Returns the weapon ID currently held by the player.
    #[must_use]
    pub fn get_weapon(&self) -> PlayerWeapon {
        num_traits::FromPrimitive::from_i32(functions::Player_GetWeapon(self)).unwrap_or_default()
    }

    /// Sets the in-game clock time visible to this player.
    #[must_use]
    pub fn set_time(&self, hour: i32, minute: i32) -> bool {
        functions::Player_SetTime(self, hour, minute)
    }

    /// Returns the player's current in-game clock time.
    #[must_use]
    pub fn get_time(&self) -> (i32, i32) {
        let mut hour = 0;
        let mut minute = 0;
        functions::Player_GetTime(self, &mut hour, &mut minute);
        (hour, minute)
    }

    /// Shows or hides the HUD clock for this player.
    #[must_use]
    pub fn toggle_clock(&self, enable: bool) -> bool {
        functions::Player_ToggleClock(self, enable)
    }

    /// Returns `true` if the HUD clock is enabled for this player.
    #[must_use]
    pub fn has_clock_enabled(&self) -> bool {
        functions::Player_HasClock(self)
    }

    /// Forces the player back to class selection on next death/spawn.
    pub fn force_class_selection(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_ForceClassSelection(&player);
        }));
    }

    /// Returns the player's wanted level.
    #[must_use]
    pub fn get_wanted_level(&self) -> i32 {
        functions::Player_GetWantedLevel(self)
    }

    /// Sets the player's melee fighting style.
    #[must_use]
    pub fn set_fighting_style(&self, style: PlayerFightingStyle) -> bool {
        functions::Player_SetFightingStyle(self, style as i32)
    }

    /// Returns the player's melee fighting style.
    #[must_use]
    pub fn get_fighting_style(&self) -> PlayerFightingStyle {
        num_traits::FromPrimitive::from_i32(functions::Player_GetFightingStyle(self))
            .unwrap_or(PlayerFightingStyle::Normal)
    }

    /// Sets the player's linear velocity vector.
    pub fn set_velocity(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetVelocity(&player, pos.x, pos.y, pos.z);
        }));
    }

    /// Returns the player's linear velocity vector.
    #[must_use]
    pub fn get_velocity(&self) -> Vector3 {
        let mut pos = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Player_GetVelocity(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Returns the player's camera position.
    #[must_use]
    pub fn get_camera_pos(&self) -> Vector3 {
        let mut pos = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Player_GetCameraPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Returns the player's camera front/direction vector.
    #[must_use]
    pub fn get_camera_front_vector(&self) -> Vector3 {
        let mut front = Vector3::default();
        functions::Player_GetCameraFrontVector(self, &mut front.x, &mut front.y, &mut front.z);
        front
    }

    /// Returns the player's camera aspect ratio.
    #[must_use]
    pub fn get_camera_aspect_ratio(&self) -> f32 {
        functions::Player_GetCameraAspectRatio(self)
    }

    /// Returns the player's camera zoom level.
    #[must_use]
    pub fn get_camera_zoom(&self) -> f32 {
        functions::Player_GetCameraZoom(self)
    }

    /// Returns the player's current camera mode.
    #[must_use]
    pub fn get_camera_mode(&self) -> u8 {
        functions::Player_GetCameraMode(self) as u8
    }

    /// Returns the player's vertical aim (`Z`) value.
    #[must_use]
    pub fn get_z_aim(&self) -> f32 {
        functions::Player_GetZAim(self)
    }

    /// Returns the player's combined aiming state struct.
    #[must_use]
    pub fn get_aim_data(&self) -> PlayerAimData {
        PlayerAimData {
            cam_front_vector: self.get_camera_front_vector(),
            cam_pos: self.get_camera_pos(),
            aim_z: self.get_z_aim(),
            cam_zoom: self.get_camera_zoom(),
            aspect_ratio: self.get_camera_aspect_ratio(),
            weapon_state: self.get_weapon_state(),
            cam_mode: self.get_camera_mode(),
        }
    }

    /// Returns the 3D distance from the player to the given coordinates.
    #[must_use]
    pub fn get_distance_from_point(&self, pos: Vector3) -> f32 {
        functions::Player_GetDistanceFromPoint(self, pos.x, pos.y, pos.z)
    }

    /// Returns the player's current interior ID.
    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::Player_GetInterior(self)
    }

    /// Teleports the player to the given world coordinates.
    pub fn set_pos(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetPos(&player, pos.x, pos.y, pos.z);
        }));
    }

    /// Returns the player's current world coordinates.
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Player_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Returns the player's current virtual world.
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Player_GetVirtualWorld(self)
    }

    /// Returns `true` if this player handle represents an NPC.
    #[must_use]
    pub fn is_npc(&self) -> bool {
        functions::Player_IsNPC(self)
    }

    /// Returns `true` if this player is streamed in for `other`.
    #[must_use]
    pub fn is_streamed_in(&self, other: &Player) -> bool {
        functions::Player_IsStreamedIn(self, other)
    }

    /// Plays a game sound effect for this player.
    #[must_use]
    pub fn play_sound(&self, sound: usize, pos: Vector3) -> bool {
        functions::Player_PlayGameSound(self, sound as i32, pos.x, pos.y, pos.z)
    }

    /// Makes this player spectate another player.
    pub fn spectate_player(&self, target: &Player, mode: PlayerSpectateMode) {
        let target_id = target.get_id();
        self.defer_api_call(Box::new(move |player| {
            let target = if let Some(target) = Player::from_id(target_id) {
                target
            } else {
                log::error!("target player with id={target_id} not found");
                return;
            };
            functions::Player_SpectatePlayer(&player, &target, mode as i32);
        }));
    }

    /// Makes this player spectate a vehicle.
    pub fn spectate_vehicle(&self, vehicle: &Vehicle, mode: PlayerSpectateMode) {
        let vehicle_id = vehicle.get_id();
        self.defer_api_call(Box::new(move |player| {
            let vehicle = if let Some(vehicle) = Vehicle::get_from_id(vehicle_id) {
                vehicle
            } else {
                log::error!("vehicle with id={vehicle_id} not found");
                return;
            };
            functions::Player_SpectateVehicle(&player, &vehicle, mode as i32);
        }));
    }

    /// Sets the player's virtual world.
    #[must_use]
    pub fn set_virtual_world(&self, vw: i32) -> bool {
        functions::Player_SetVirtualWorld(self, vw)
    }

    /// Restricts the player to a 2D world boundary rectangle.
    #[must_use]
    pub fn set_world_bounds(&self, coords: Vector4) -> bool {
        functions::Player_SetWorldBounds(self, coords.x, coords.y, coords.z, coords.w)
    }

    /// Removes any active world boundary restriction.
    #[must_use]
    pub fn clear_world_bounds(&self) -> bool {
        functions::Player_ClearWorldBounds(self)
    }

    /// Returns the player's current world boundary rectangle.
    #[must_use]
    pub fn get_world_bounds(&self) -> Vector4 {
        let mut pos = Vector4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        functions::Player_GetWorldBounds(self, &mut pos.x, &mut pos.y, &mut pos.z, &mut pos.w);
        pos
    }

    /// Clears all active animations on this player.
    pub fn clear_animations(&self, sync_type: PlayerAnimationSyncType) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_ClearAnimations(&player, sync_type as i32);
        }));
    }

    /// Returns the origin and hit position of the player's last shot.
    #[must_use]
    pub fn get_last_shot_vectors(&self) -> PlayerBulletData {
        let mut data = PlayerBulletData::default();
        functions::Player_GetLastShotVectors(
            self,
            &mut data.origin.x,
            &mut data.origin.y,
            &mut data.origin.z,
            &mut data.hit_pos.x,
            &mut data.hit_pos.y,
            &mut data.hit_pos.z,
        );
        data
    }

    /// Returns the player currently targeted by this player's camera.
    #[must_use]
    pub fn get_camera_target_player(&self) -> Option<Player> {
        functions::Player_GetCameraTargetPlayer(self)
    }

    /// Returns the actor currently targeted by this player's camera.
    #[must_use]
    pub fn get_camera_target_actor(&self) -> Option<Actor> {
        functions::Player_GetCameraTargetActor(self)
    }

    /// Returns the global object targeted by this player's camera.
    #[must_use]
    pub fn get_camera_target_object(&self) -> Option<Object> {
        functions::Player_GetCameraTargetObject(self)
    }

    /// Returns the vehicle targeted by this player's camera.
    #[must_use]
    pub fn get_camera_target_vehicle(&self) -> Option<Vehicle> {
        functions::Player_GetCameraTargetVehicle(self)
    }

    /// Returns the per-player object targeted by this player's camera.
    #[must_use]
    pub fn get_camera_target_player_object(&self) -> Option<PlayerObject> {
        functions::Player_GetCameraTargetPlayerObject(self)
    }

    /// Places the player into the specified vehicle seat.
    pub fn put_in_vehicle(&self, vehicle: &Vehicle, seat_id: i32) {
        let vehicle_id = vehicle.get_id();
        self.defer_api_call(Box::new(move |player| {
            let vehicle = if let Some(vehicle) = Vehicle::get_from_id(vehicle_id) {
                vehicle
            } else {
                log::error!("vehicle with id={vehicle_id} not found");
                return;
            };
            functions::Player_PutInVehicle(&player, &vehicle, seat_id);
        }));
    }

    /// Removes a default GTA world building/object for this player.
    #[must_use]
    pub fn remove_building(&self, model: i32, pos: Vector3, radius: f32) -> bool {
        functions::Player_RemoveBuilding(self, model, pos.x, pos.y, pos.z, radius)
    }

    /// Returns the count of removed default buildings for this player.
    #[must_use]
    pub fn get_buildings_removed(&self) -> i32 {
        functions::Player_GetBuildingsRemoved(self)
    }

    /// Ejects the player from their current vehicle.
    pub fn remove_from_vehicle(&self, force: bool) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_RemoveFromVehicle(&player, force);
        }));
    }

    /// Removes a radar map icon for this player.
    #[must_use]
    pub fn remove_map_icon(&self, icon_id: i32) -> bool {
        functions::Player_RemoveMapIcon(self, icon_id)
    }

    /// Creates a radar map icon visible only to this player.
    #[must_use]
    pub fn set_map_icon(
        &self,
        icon_id: i32,
        pos: Vector3,
        icon_type: i32,
        colour: Colour,
        style: MapIconStyle,
    ) -> bool {
        functions::Player_SetMapIcon(
            self,
            icon_id,
            pos.x,
            pos.y,
            pos.z,
            icon_type,
            colour.rgba(),
            style as i32,
        )
    }

    /// Removes all weapons from the player.
    #[must_use]
    pub fn reset_weapons(&self) -> bool {
        functions::Player_ResetWeapons(self)
    }

    /// Sets ammo for a specific weapon ID.
    #[must_use]
    pub fn set_ammo(&self, data: WeaponSlotData) -> bool {
        functions::Player_SetAmmo(self, data.id as u8, data.ammo)
    }

    /// Switches the player's currently armed weapon.
    #[must_use]
    pub fn set_armed_weapon(&self, weapon: PlayerWeapon) -> bool {
        functions::Player_SetArmedWeapon(self, weapon as u8)
    }

    /// Displays a floating chat bubble above the player's head.
    #[must_use]
    pub fn set_chat_bubble(
        &self,
        text: &str,
        colour: Colour,
        drawdistance: f32,
        expiretime: i32,
    ) -> bool {
        functions::Player_SetChatBubble(self, text, colour.rgba(), drawdistance, expiretime)
    }

    /// Teleports the player while resolving a safe ground `Z` coordinate.
    pub fn set_pos_find_z(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetPosFindZ(&player, pos.x, pos.y, pos.z);
        }));
    }

    /// Sets the player's skill level for a weapon skill category.
    #[must_use]
    pub fn set_skill_level(&self, weapon: PlayerWeaponSkill, level: i32) -> bool {
        functions::Player_SetSkillLevel(self, weapon as u8, level)
    }

    /// Sets the player's active special action.
    #[must_use]
    pub fn set_special_action(&self, action: PlayerSpecialAction) -> bool {
        functions::Player_SetSpecialAction(self, action as u32)
    }

    /// Shows or hides `other`'s nametag for this player.
    #[must_use]
    pub fn show_name_tag(&self, other: &Player, enable: bool) -> bool {
        functions::Player_ShowNameTagForPlayer(self, other, enable)
    }

    /// Enables or disables player movement controls (freeze/unfreeze).
    #[must_use]
    pub fn toggle_controllable(&self, enable: bool) -> bool {
        functions::Player_ToggleControllable(self, enable)
    }

    /// Enables or disables spectate mode.
    pub fn toggle_spectating(&self, enable: bool) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_ToggleSpectating(&player, enable);
        }));
    }

    /// Plays an animation on the player.
    #[must_use]
    pub fn apply_animation(
        &self,
        animation_data: AnimationData,
        sync: PlayerAnimationSyncType,
    ) -> bool {
        functions::Player_ApplyAnimation(
            self,
            &animation_data.get_animation_library(),
            &animation_data.get_name(),
            animation_data.delta,
            animation_data.looping,
            animation_data.lock_x,
            animation_data.lock_y,
            animation_data.freeze,
            animation_data.time as u32,
            sync as i32,
        )
    }

    /// Opens the interactive attachment editor for an attached object slot.
    #[must_use]
    pub fn edit_attached_object(&self, index: i32) -> bool {
        functions::Player_EditAttachedObject(self, index)
    }

    /// Enables or disables camera target detection.
    #[must_use]
    pub fn enable_camera_target(&self, enable: bool) -> bool {
        functions::Player_EnableCameraTarget(self, enable)
    }

    /// Enables or disables vehicle stunt bonuses for this player.
    #[must_use]
    pub fn enable_stunt_bonus(&self, enable: bool) -> bool {
        functions::Player_EnableStuntBonus(self, enable)
    }

    /// Returns total ammo for the player's currently held weapon.
    #[must_use]
    pub fn get_ammo(&self) -> i32 {
        functions::Player_GetPlayerAmmo(self)
    }

    /// Returns the player's current animation index.
    #[must_use]
    pub fn get_animation_index(&self) -> i32 {
        functions::Player_GetAnimationIndex(self)
    }

    /// Returns the library and name of the player's current animation.
    #[must_use]
    pub fn get_animation_name(&self) -> Option<(String, String)> {
        let index = self.get_animation_index();
        let mut lib = String::new();
        let mut name = String::new();
        if functions::Player_GetAnimationName(index, &mut lib, 64, &mut name, 64) {
            Some((lib, name))
        } else {
            None
        }
    }

    /// Returns the player's facing angle in degrees.
    #[must_use]
    pub fn get_facing_angle(&self) -> f32 {
        functions::Player_GetFacingAngle(self)
    }

    /// Returns the player's IPv4 address string.
    #[must_use]
    pub fn get_ip(&self) -> String {
        let mut ip = String::new();
        functions::Player_GetIp(self, &mut ip, MAX_IP_LEN);
        ip
    }

    /// Returns the player's current special action.
    #[must_use]
    pub fn get_special_action(&self) -> PlayerSpecialAction {
        num_traits::FromPrimitive::from_i32(functions::Player_GetSpecialAction(self))
            .unwrap_or(PlayerSpecialAction::None)
    }

    /// Returns the vehicle ID the player is currently inside.
    #[must_use]
    pub fn get_vehicle_id(&self) -> i32 {
        functions::Player_GetVehicleID(self)
    }

    /// Returns the seat ID the player is occupying.
    #[must_use]
    pub fn get_vehicle_seat(&self) -> i32 {
        functions::Player_GetVehicleSeat(self)
    }

    /// Returns the weapon ID and ammo in the given slot.
    #[must_use]
    pub fn get_weapon_data(&self, slot: i32) -> WeaponSlotData {
        let mut ammo: i32 = 0;
        let mut id: i32 = 0;
        functions::Player_GetWeaponData(self, slot, &mut id, &mut ammo);
        WeaponSlotData {
            ammo: ammo as _,
            id: num_traits::FromPrimitive::from_i32(id).unwrap_or_default(),
        }
    }

    /// Returns the player's current weapon state.
    #[must_use]
    pub fn get_weapon_state(&self) -> PlayerWeaponState {
        num_traits::FromPrimitive::from_i32(functions::Player_GetWeaponState(self))
            .unwrap_or(PlayerWeaponState::Unknown)
    }

    /// Smoothly interpolates the player's camera position.
    #[must_use]
    pub fn interpolate_camera_pos(
        &self,
        from: Vector3,
        to: Vector3,
        time: i32,
        cut: PlayerCameraCutType,
    ) -> bool {
        functions::Player_InterpolateCameraPos(
            self, from.x, from.y, from.z, to.x, to.y, to.z, time, cut as i32,
        )
    }

    /// Smoothly interpolates the player's camera look-at target.
    #[must_use]
    pub fn interpolate_camera_look_at(
        &self,
        from: Vector3,
        to: Vector3,
        time: i32,
        cut: PlayerCameraCutType,
    ) -> bool {
        functions::Player_InterpolateCameraLookAt(
            self, from.x, from.y, from.z, to.x, to.y, to.z, time, cut as i32,
        )
    }

    /// Returns `true` if the given attached-object slot is occupied.
    #[must_use]
    pub fn is_attached_object_slot_used(&self, index: i32) -> bool {
        functions::Player_IsPlayerAttachedObjectSlotUsed(self, index)
    }

    /// Attaches the player's camera to a global object.
    #[must_use]
    pub fn attach_camera_to_object(&self, object: &Object) -> bool {
        functions::Player_AttachCameraToObject(self, object)
    }

    /// Attaches the player's camera to a per-player object.
    #[must_use]
    pub fn attach_camera_to_player_object(&self, object: &PlayerObject) -> bool {
        functions::Player_AttachCameraToPlayerObject(self, object)
    }

    /// Returns the player's current input key bitflags and axes.
    #[must_use]
    pub fn get_keys(&self) -> PlayerKeyData {
        let mut keys = 0;
        let mut updown = 0;
        let mut leftright = 0;
        functions::Player_GetKeys(self, &mut keys, &mut updown, &mut leftright);
        PlayerKeyData {
            keys: keys as _,
            left_right: leftright as _,
            up_down: updown as _,
        }
    }

    #[must_use]
    pub fn get_surfing_object(&self) -> Option<Object> {
        functions::Player_GetSurfingObject(self)
    }

    #[must_use]
    pub fn get_surfing_vehicle(&self) -> Option<Vehicle> {
        functions::Player_GetSurfingVehicle(self)
    }

    #[must_use]
    pub fn get_surfing_player_object(&self) -> Option<PlayerObject> {
        functions::Player_GetSurfingPlayerObject(self)
    }

    /// Returns the player's surfing attachment offsets.
    #[must_use]
    pub fn get_surfing_offsets(&self) -> Vector3 {
        let mut offsets = Vector3::default();
        functions::Player_GetSurfingOffsets(self, &mut offsets.x, &mut offsets.y, &mut offsets.z);
        offsets
    }

    /// Returns the player's rotation quaternion `(x, y, z, w)`.
    #[must_use]
    pub fn get_rotation_quat(&self) -> (f32, f32, f32, f32) {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        let mut w = 0.0;
        functions::Player_GetRotationQuat(self, &mut x, &mut y, &mut z, &mut w);
        (x, y, z, w)
    }

    /// Returns the player currently aimed at by the crosshair.
    /// Unlike `get_camera_target_player`, this checks weapon crosshair aim.
    #[must_use]
    pub fn get_target_player(&self) -> Option<Player> {
        functions::Player_GetTargetPlayer(self)
    }

    /// Returns the actor currently targeted (same as `get_camera_target_actor`).
    /// Note: open.mp C-API has no separate crosshair-actor target function.
    #[must_use]
    pub fn get_target_actor(&self) -> Option<Actor> {
        functions::Player_GetCameraTargetActor(self)
    }

    /// Returns `true` if the player is inside the specified vehicle.
    #[must_use]
    pub fn is_in_vehicle(&self, target_vehicle: &Vehicle) -> bool {
        functions::Player_IsInVehicle(self, target_vehicle)
    }

    /// Returns `true` if the player is inside any vehicle.
    #[must_use]
    pub fn is_in_any_vehicle(&self) -> bool {
        functions::Player_IsInAnyVehicle(self)
    }

    /// Returns `true` if the player is within `range` of `(x, y, z)`.
    #[must_use]
    pub fn is_in_range_of_point(&self, range: f32, coord: Vector3) -> bool {
        functions::Player_IsInRangeOfPoint(self, range, coord.x, coord.y, coord.z)
    }

    /// Plays a police crime report radio audio cue for this player.
    #[must_use]
    pub fn play_crime_report(&self, suspect: &Player, crime: i32) -> bool {
        functions::Player_PlayCrimeReport(self, suspect, crime)
    }

    /// Removes the attached object in the given slot.
    #[must_use]
    pub fn remove_attached_object(&self, index: i32) -> bool {
        functions::Player_RemoveAttachedObject(self, index)
    }

    /// Sets the player's facing angle in degrees.
    #[must_use]
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::Player_SetFacingAngle(self, angle)
    }

    /// Overrides this player's marker colour as seen by `other`.
    #[must_use]
    pub fn set_marker_for_player(&self, other: &Player, colour: Colour) -> bool {
        functions::Player_SetMarkerForPlayer(self, other, colour.rgba())
    }

    /// Returns this player's marker colour as seen by `other`.
    #[must_use]
    pub fn get_marker_for_player(&self, other: &Player) -> Colour {
        Colour::from_rgba(functions::Player_GetMarkerForPlayer(self, other))
    }

    /// Enables or disables pause-map right-click teleporting.
    #[must_use]
    pub fn allow_teleport(&self, allow: bool) -> bool {
        functions::Player_AllowTeleport(self, allow)
    }

    /// Returns `true` if map teleporting is enabled for this player.
    #[must_use]
    pub fn is_teleport_allowed(&self) -> bool {
        functions::Player_IsTeleportAllowed(self)
    }

    #[must_use]
    pub fn set_remote_vehicle_collisions(&self, collide: bool) -> bool {
        functions::Player_DisableRemoteVehicleCollisions(self, !collide)
    }
    /// Shows the mouse cursor for textdraw selection.
    #[must_use]
    pub fn select_text_draw(&self, hover_colour: Colour) -> bool {
        functions::Player_SelectTextDraw(self, hover_colour.rgba())
    }

    /// Cancels textdraw selection and hides the mouse cursor.
    #[must_use]
    pub fn cancel_select_text_draw(&self) -> bool {
        functions::Player_CancelSelectTextDraw(self)
    }

    /// Sends a client memory/anti-cheat check request.
    #[must_use]
    pub fn send_client_check(
        &self,
        action_type: i32,
        address: i32,
        offset: i32,
        count: i32,
    ) -> bool {
        functions::Player_SendClientCheck(self, action_type, address, offset, count)
    }

    /// Forces the player to spawn immediately using their spawn info.
    pub fn spawn(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_Spawn(&player);
        }));
    }

    /// Returns the player's GPCI serial hash.
    #[must_use]
    pub fn gpci(&self) -> String {
        let mut output = String::new();
        functions::Player_GPCI(self, &mut output, GPCI_LEN);
        output
    }

    /// Returns `true` if the player is logged in as RCON admin.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        functions::Player_IsAdmin(self)
    }

    /// Kicks the player from the server.
    pub fn kick(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_Kick(&player);
        }));
    }

    /// Displays a GameText banner on the player's screen.
    #[must_use]
    pub fn show_game_text(&self, msg: &str, time: i32, style: i32) -> bool {
        functions::Player_ShowGameText(self, msg, time, style)
    }

    /// Hides the specified GameText style from the player's screen.
    #[must_use]
    pub fn hide_game_text(&self, style: i32) -> bool {
        functions::Player_HideGameText(self, style)
    }

    /// Returns `true` if the specified GameText style is currently shown.
    #[must_use]
    pub fn has_game_text(&self, style: i32) -> bool {
        functions::Player_HasGameText(self, style)
    }

    #[must_use]
    /// Returns the text and metadata of an active GameText banner.
    pub fn get_game_text(
        &self,
        style: i32,
        message: &mut String,
        time: &mut i32,
        remaining: &mut i32,
    ) -> bool {
        functions::Player_GetGameText(self, style, message, 32, time, remaining)
    }

    /// Bans the player from the server.
    pub fn ban(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_Ban(&player);
        }));
    }

    /// Bans the player with a recorded reason string.
    pub fn ban_ex(&self, msg: &str) {
        let msg = msg.to_owned();
        self.defer_api_call(Box::new(move |player| {
            functions::Player_BanEx(&player, &msg);
        }));
    }

    /// Sends a chat message spoofed as coming from another player.
    #[must_use]
    pub fn send_message_to_player(&self, sender: &Player, message: &str) -> bool {
        functions::Player_SendMessageToPlayer(self, sender, message)
    }

    /// Returns the player's SA-MP / open.mp client version string.
    #[must_use]
    pub fn get_version(&self) -> String {
        let mut output = String::new();
        functions::Player_GetVersion(self, &mut output, MAX_VERSION_LEN);
        output
    }

    /// Returns the player's skill level for the specified weapon skill.
    #[must_use]
    pub fn get_skill_level(&self, skill: i32) -> i32 {
        functions::Player_GetSkillLevel(self, skill)
    }

    /// Returns the player's current spectate target state.
    #[must_use]
    pub fn get_spectate_id(&self) -> i32 {
        functions::Player_GetPlayerSpectateID(self)
    }

    #[must_use]
    pub fn get_spectate_data(&self) -> PlayerSpectateData {
        let mut spectate_data = PlayerSpectateData {
            spectating: false,
            spectate_id: self.get_spectate_id(),
            spectate_type: num_traits::FromPrimitive::from_i32(functions::Player_GetSpectateType(
                self,
            ))
            .unwrap_or(SpectateType::None),
        };
        spectate_data.spectating = spectate_data.spectate_id != 0xFFFF;
        spectate_data
    }

    /// Returns the player's raw numeric IPv4 address.
    #[must_use]
    pub fn get_raw_ip(&self) -> u32 {
        functions::Player_GetRawIp(self)
    }

    /// Sets per-player gravity.
    pub fn set_gravity(&self, gravity: f32) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetGravity(&player, gravity);
        }));
    }

    #[must_use]
    /// Returns the player's current gravity.
    pub fn get_gravity(&self) -> f32 {
        functions::Player_GetGravity(self)
    }

    /// Sets whether this player has RCON admin privileges.
    #[must_use]
    pub fn set_admin(&self, set: bool) -> bool {
        functions::Player_SetAdmin(self, set)
    }

    /// Returns `true` if the player has spawned.
    #[must_use]
    pub fn is_spawned(&self) -> bool {
        functions::Player_IsSpawned(self)
    }

    /// Returns `true` if player controls are currently enabled.
    #[must_use]
    pub fn is_controllable(&self) -> bool {
        functions::Player_IsControllable(self)
    }

    /// Returns `true` if camera targeting is enabled.
    #[must_use]
    pub fn is_camera_target_enabled(&self) -> bool {
        functions::Player_IsCameraTargetEnabled(self)
    }

    /// Enables or disables ghost mode (no collision).
    #[must_use]
    pub fn toggle_ghost_mode(&self, toggle: bool) -> bool {
        functions::Player_ToggleGhostMode(self, toggle)
    }

    /// Returns `true` if ghost mode is enabled.
    #[must_use]
    pub fn get_ghost_mode(&self) -> bool {
        functions::Player_GetGhostMode(self)
    }

    /// Enables or disables weapon firing for this player.
    #[must_use]
    pub fn allow_weapons(&self, allow: bool) -> bool {
        functions::Player_AllowWeapons(self, allow)
    }

    /// Returns `true` if this player is allowed to fire weapons.
    #[must_use]
    pub fn are_weapons_allowed(&self) -> bool {
        functions::Player_AreWeaponsAllowed(self)
    }

    /// Returns the client launcher type used by the player.
    #[must_use]
    pub fn is_using_official_client(&self) -> bool {
        functions::Player_IsPlayerUsingOfficialClient(self)
    }

    #[must_use]
    pub fn get_animation_data(&self) -> PlayerAnimationData {
        PlayerAnimationData {
            id: functions::Player_GetAnimationIndex(self) as u16,
            flags: functions::Player_GetAnimationFlags(self) as u16,
        }
    }

    /// Returns `true` if the player is performing a drive-by shot.
    #[must_use]
    pub fn is_in_drive_by_mode(&self) -> bool {
        functions::Player_IsInDriveByMode(self)
    }

    /// Returns `true` if the player is currently cuffed.
    #[must_use]
    pub fn is_cuffed(&self) -> bool {
        functions::Player_IsCuffed(self)
    }

    /// Returns the player's active custom skin ID.
    #[must_use]
    pub fn get_custom_skin(&self) -> i32 {
        functions::Player_GetCustomSkin(self)
    }

    /// Redirects the player's custom model download to the given URL.
    #[must_use]
    pub fn redirect_download(&self, url: &str) -> bool {
        models::functions::CustomModel_RedirectDownload(self, url)
    }

    /// Creates a standard red checkpoint for this player.
    #[must_use]
    pub fn set_player_checkpoint(&self, centre_position: Vector3, radius: f32) -> bool {
        checkpoints::functions::Checkpoint_Set(
            self,
            centre_position.x,
            centre_position.y,
            centre_position.z,
            radius,
        )
    }

    /// Hides the player's standard checkpoint.
    #[must_use]
    pub fn disable_player_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_Disable(self)
    }

    /// Returns `true` if the player is inside their standard checkpoint.
    #[must_use]
    pub fn is_player_in_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_IsPlayerIn(self)
    }

    /// Creates a race checkpoint for this player.
    #[must_use]
    pub fn set_player_race_checkpoint(
        &self,
        race_check_point_type: RaceCheckpointType,
        centre_position: Vector3,
        next_position: Vector3,
        radius: f32,
    ) -> bool {
        checkpoints::functions::RaceCheckpoint_Set(
            self,
            race_check_point_type as i32,
            centre_position.x,
            centre_position.y,
            centre_position.z,
            next_position.x,
            next_position.y,
            next_position.z,
            radius,
        )
    }

    /// Hides the player's race checkpoint.
    #[must_use]
    pub fn disable_player_race_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_Disable(self)
    }

    /// Returns `true` if the player is inside their race checkpoint.
    #[must_use]
    pub fn is_player_in_race_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_IsPlayerIn(self)
    }

    /// Returns `true` if a standard checkpoint is active.
    #[must_use]
    pub fn is_player_checkpoint_active(&self) -> bool {
        checkpoints::functions::Checkpoint_IsActive(self)
    }

    /// Returns the player's active standard checkpoint data.
    #[must_use]
    pub fn get_player_checkpoint(&self) -> PlayerCheckPointData {
        let mut center_pos = Vector3::default();
        let mut radius = 0.0;
        checkpoints::functions::Checkpoint_Get(
            self,
            &mut center_pos.x,
            &mut center_pos.y,
            &mut center_pos.z,
            &mut radius,
        );
        PlayerCheckPointData::new(center_pos, radius)
    }

    /// Returns `true` if a race checkpoint is active.
    #[must_use]
    pub fn is_player_race_checkpoint_active(&self) -> bool {
        checkpoints::functions::RaceCheckpoint_IsActive(self)
    }

    /// Returns the player's active race checkpoint data.
    #[must_use]
    pub fn get_player_race_checkpoint(&self) -> PlayerRaceCheckPointData {
        let mut center_pos = Vector3::default();
        let mut next_pos = Vector3::default();
        let mut radius = 0.0;
        checkpoints::functions::RaceCheckpoint_Get(
            self,
            &mut center_pos.x,
            &mut center_pos.y,
            &mut center_pos.z,
            &mut next_pos.x,
            &mut next_pos.y,
            &mut next_pos.z,
            &mut radius,
        );
        PlayerRaceCheckPointData::new(center_pos, next_pos, radius)
    }

    /// Updates the player's spawn configuration for the next spawn.
    #[must_use]
    pub fn set_spawn_info(&self, player_class: PlayerClass) -> bool {
        functions::Player_SetSpawnInfo(
            self,
            player_class.team,
            player_class.skin,
            player_class.spawn.x,
            player_class.spawn.y,
            player_class.spawn.z,
            player_class.angle,
            player_class.weapons[0].id as u8,
            player_class.weapons[0].ammo,
            player_class.weapons[1].id as u8,
            player_class.weapons[1].ammo,
            player_class.weapons[2].id as u8,
            player_class.weapons[2].ammo,
        )
    }

    /// Returns the player's current spawn configuration.
    #[must_use]
    pub fn get_spawn_info(&self) -> PlayerClass {
        let mut player_class = PlayerClass::default();
        let (mut weapon1, mut ammo1, mut weapon2, mut ammo2, mut weapon3, mut ammo3): (
            u8,
            u32,
            u8,
            u32,
            u8,
            u32,
        ) = (0, 0, 0, 0, 0, 0);
        functions::Player_GetSpawnInfo(
            self,
            &mut player_class.team,
            &mut player_class.skin,
            &mut player_class.spawn.x,
            &mut player_class.spawn.y,
            &mut player_class.spawn.z,
            &mut player_class.angle,
            &mut weapon1,
            &mut ammo1,
            &mut weapon2,
            &mut ammo2,
            &mut weapon3,
            &mut ammo3,
        );
        player_class.weapons[0].id =
            num_traits::FromPrimitive::from_u8(weapon1).unwrap_or_default();
        player_class.weapons[0].ammo = ammo1;
        player_class.weapons[1].id =
            num_traits::FromPrimitive::from_u8(weapon2).unwrap_or_default();
        player_class.weapons[1].ammo = ammo2;
        player_class.weapons[2].id =
            num_traits::FromPrimitive::from_u8(weapon3).unwrap_or_default();
        player_class.weapons[2].ammo = ammo3;
        player_class
    }

    /// Shows a dialog window to this player.
    #[must_use]
    pub fn show_dialog(
        &self,
        dialog: i32,
        style: DialogStyle,
        title: &str,
        body: &str,
        button1: &str,
        button2: &str,
    ) -> bool {
        dialogs::functions::Dialog_Show(self, dialog, style as i32, title, body, button1, button2)
    }

    /// Returns the currently open dialog ID, if any.
    #[must_use]
    pub fn get_dialog_id(&self) -> i32 {
        functions::Player_GetDialog(self)
    }

    /// Hides any open dialog for this player.
    #[must_use]
    pub fn hide_dialog(&self) -> bool {
        dialogs::functions::Dialog_Hide(self)
    }

    /// Returns metadata for the player's currently open dialog.
    #[must_use]
    pub fn get_dialog_data(&self) -> Option<DialogData> {
        let mut id = 0;
        let mut style = 0;
        let mut title = String::new();
        let mut body = String::new();
        let mut button1 = String::new();
        let mut button2 = String::new();

        if functions::Player_GetDialogData(
            self,
            &mut id,
            &mut style,
            &mut title,
            128,
            &mut body,
            1024,
            &mut button1,
            64,
            &mut button2,
            64,
        ) {
            Some(DialogData {
                id,
                style: num_traits::FromPrimitive::from_i32(style).unwrap_or(DialogStyle::MsgBox),
                title,
                body,
                button1,
                button2,
            })
        } else {
            None
        }
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Player_GetID(self)
    }

    #[must_use]
    pub fn from_id(player_id: i32) -> Option<Player> {
        functions::Player_FromID(player_id)
    }

    /// Returns the classic menu currently shown to this player.
    #[must_use]
    pub fn get_menu(&self) -> Option<Menu> {
        functions::Player_GetMenu(self)
    }

    /// Opens the interactive editor for a global object.
    #[must_use]
    pub fn edit_object(&self, object: &Object) -> bool {
        objects::functions::Object_BeginEditing(self, object)
    }

    /// Enables mouse cursor mode for selecting objects.
    #[must_use]
    pub fn select_object(&self) -> bool {
        objects::functions::Object_BeginSelecting(self)
    }

    /// Ends any active object editing session.
    #[must_use]
    pub fn end_object_editing(&self) -> bool {
        objects::functions::Object_EndEditing(self)
    }

    /// Creates a per-player object visible only to this player.
    #[must_use]
    pub fn create_player_object(
        &self,
        model_id: i32,
        position: Vector3,
        rotation: Vector3,
        draw_distance: f32,
    ) -> Option<PlayerObject> {
        let mut _id = -1;
        objects::functions::PlayerObject_Create(
            self,
            model_id,
            position.x,
            position.y,
            position.z,
            rotation.x,
            rotation.y,
            rotation.z,
            draw_distance,
            &mut _id,
        )
    }

    /// Destroys a per-player object owned by this player.
    #[must_use]
    pub fn destroy_player_object(&self, object: PlayerObject) -> bool {
        objects::functions::PlayerObject_Destroy(self, &object)
    }

    /// Opens the interactive editor for a per-player object.
    #[must_use]
    pub fn edit_player_object(&self, object: &PlayerObject) -> bool {
        objects::functions::PlayerObject_BeginEditing(self, object)
    }

    /// Looks up a per-player object owned by this player by ID.
    #[must_use]
    pub fn get_player_object_from_id(&self, id: i32) -> Option<PlayerObject> {
        objects::functions::PlayerObject_FromID(self, id)
    }

    /// Creates a per-player `PlayerTextDraw` at the given screen position.
    #[must_use]
    pub fn create_player_text_draw(&self, position: Vector2, text: &str) -> Option<PlayerTextDraw> {
        let mut _id = 0;
        textdraws::functions::PlayerTextDraw_Create(self, position.x, position.y, text, &mut _id)
    }

    /// Destroys a per-player `PlayerTextDraw` owned by this player.
    #[must_use]
    pub fn player_text_draw_destroy(&self, textdraw: &PlayerTextDraw) -> bool {
        textdraws::functions::PlayerTextDraw_Destroy(self, textdraw)
    }

    #[must_use]
    pub fn create_player_text_label_on_player(
        &self,
        attached_player: &Player,
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        los: bool,
    ) -> Option<PlayerTextLabel> {
        let mut _id = 0;
        textlabels::functions::PlayerTextLabel_Create(
            self,
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            attached_player,
            &Vehicle::new(std::ptr::null()),
            los,
            &mut _id,
        )
    }

    #[must_use]
    pub fn create_player_text_label_on_vehicle(
        &self,
        attached_vehicle: &Vehicle,
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        los: bool,
    ) -> Option<PlayerTextLabel> {
        let mut _id = 0;
        textlabels::functions::PlayerTextLabel_Create(
            self,
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            &Player::new(std::ptr::null()),
            attached_vehicle,
            los,
            &mut _id,
        )
    }

    #[must_use]
    /// Creates a per-player 3D text label visible only to this player.
    pub fn create_player_text_label(
        &self,
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        los: bool,
    ) -> Option<PlayerTextLabel> {
        let mut _id = 0;
        textlabels::functions::PlayerTextLabel_Create(
            self,
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            &Player::new(std::ptr::null()),
            &Vehicle::new(std::ptr::null()),
            los,
            &mut _id,
        )
    }

    #[must_use]
    /// Destroys a per-player 3D text label owned by this player.
    pub fn delete_player_text_label(&self, textlabel: PlayerTextLabel) -> bool {
        textlabels::functions::PlayerTextLabel_Destroy(self, &textlabel)
    }

    /// Returns `true` if the player is currently inside a mod shop.
    #[must_use]
    pub fn is_player_in_mod_shop(&self) -> bool {
        functions::Player_IsInModShop(self)
    }

    #[must_use]
    /// Returns the siren state of the player's current vehicle.
    pub fn get_player_siren_state(&self) -> i32 {
        functions::Player_GetSirenState(self)
    }

    #[must_use]
    /// Returns the landing gear state of the player's current aircraft.
    pub fn get_player_landing_gear_state(&self) -> i32 {
        functions::Player_GetLandingGearState(self)
    }

    #[must_use]
    /// Returns the Hydra thruster angle of the player's aircraft.
    pub fn get_player_hydra_reactor_angle(&self) -> u32 {
        functions::Player_GetHydraReactorAngle(self)
    }

    #[must_use]
    /// Returns the speed of the train currently driven by the player.
    pub fn get_player_train_speed(&self) -> f32 {
        functions::Player_GetTrainSpeed(self)
    }

    /// Retrieves formatted network statistics for this player.
    #[must_use]
    pub fn get_net_stats(&self) -> String {
        let mut output = String::new();
        functions::Player_GetNetworkStats(self, &mut output, MAX_NET_STATS_LEN);
        output
    }

    /// Retrieves the player's `IP:Port` string.
    #[must_use]
    pub fn net_stats_get_ip_port(&self) -> String {
        let mut output = String::new();
        functions::Player_NetStatsGetIpPort(self, &mut output, MAX_IP_PORT_LEN);
        output
    }

    /// Attaches an object model to a bone slot on the player.
    #[must_use]
    pub fn set_attached_object(&self, index: i32, attachment: ObjectAttachmentSlotData) -> bool {
        functions::Player_SetAttachedObject(
            self,
            index,
            attachment.model,
            attachment.bone,
            attachment.offset.x,
            attachment.offset.y,
            attachment.offset.z,
            attachment.rotation.x,
            attachment.rotation.y,
            attachment.rotation.z,
            attachment.scale.x,
            attachment.scale.y,
            attachment.scale.z,
            attachment.colour1.argb(),
            attachment.colour2.argb(),
        )
    }

    /// Returns metadata for the specified attached-object slot.
    #[must_use]
    pub fn get_attached_object(&self, index: i32) -> ObjectAttachmentSlotData {
        let mut attachment = ObjectAttachmentSlotData::default();
        let mut colour1 = 0;
        let mut colour2 = 0;
        functions::Player_GetAttachedObject(
            self,
            index,
            &mut attachment.model,
            &mut attachment.bone,
            &mut attachment.offset.x,
            &mut attachment.offset.y,
            &mut attachment.offset.z,
            &mut attachment.rotation.x,
            &mut attachment.rotation.y,
            &mut attachment.rotation.z,
            &mut attachment.scale.x,
            &mut attachment.scale.y,
            &mut attachment.scale.z,
            &mut colour1,
            &mut colour2,
        );
        attachment.colour1 = Colour::from_argb(colour1 as u32);
        attachment.colour2 = Colour::from_argb(colour2 as u32);
        attachment
    }

    /// Returns `true` if the player is using the official open.mp launcher.
    #[must_use]
    pub fn is_using_omp(&self) -> bool {
        functions::Player_IsUsingOmp(self)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let player_id = self.get_id();
        queue_api_call(Box::new(move || {
            let player = if let Some(player) = Self::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            callback(player);
        }));
    }
}

