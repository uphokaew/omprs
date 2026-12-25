//! Safe wrapper for open.mp map gang zones.
//!
//! Supports creation, visibility, flashing, colours, and enter/leave checks.

pub mod events;
pub mod functions;

use crate::{
    players::Player,
    runtime::queue_api_call,
    types::{colour::Colour, vector::Vector2},
};

pub use functions::load_functions;

use std::ffi::c_void;

/// 2D bounding box defining a `GangZone`.
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct GangZonePos {
    /// Minimum corner (west `x`, south `y`).
    pub min: Vector2,
    /// Maximum corner (east `x`, north `y`).
    pub max: Vector2,
}

impl GangZonePos {
    #[must_use]
    pub fn new(min: Vector2, max: Vector2) -> Self {
        GangZonePos { min, max }
    }
}

/// Handle to an open.mp `GangZone`.
pub struct GangZone {
    handle: *const c_void,
}

impl GangZone {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// Creates a new coloured zone on the radar/map.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let zone = GangZone::create(GangZonePos {
    ///     min: Vector2::new(-100.0, -100.0),
    ///     max: Vector2::new(100.0, 100.0),
    /// });
    /// ```
    #[must_use]
    pub fn create(pos: GangZonePos) -> Option<Self> {
        let mut _id = 0;
        functions::GangZone_Create(pos.min.x, pos.min.y, pos.max.x, pos.max.y, &mut _id)
    }

    /// Destroys the gang zone.
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(move |gangzone| {
            functions::GangZone_Destroy(&gangzone);
        }));
    }

    /// Shows the gang zone to a specific player with the given colour.
    pub fn show_for_player(&self, player: &Player, colour: Colour) {
        let player_id = player.get_id();
        self.defer_api_call(Box::new(move |gangzone| {
            let player = if let Some(player) = Player::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            functions::GangZone_ShowForPlayer(&player, &gangzone, colour.rgba());
        }));
    }

    /// Shows the gang zone to all players.
    pub fn show_for_all(&self, colour: Colour) {
        self.defer_api_call(Box::new(move |gangzone| {
            functions::GangZone_FlashForAll(&gangzone, colour.rgba());
        }));
    }

    /// Hides the gang zone from a specific player.
    pub fn hide_for_player(&self, player: &Player) {
        let player_id = player.get_id();
        self.defer_api_call(Box::new(move |gangzone| {
            let player = if let Some(player) = Player::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            functions::GangZone_HideForPlayer(&player, &gangzone);
        }));
    }

    /// Hides the gang zone from all players.
    pub fn hide_for_all(&self) {
        self.defer_api_call(Box::new(move |gangzone| {
            functions::GangZone_HideForAll(&gangzone);
        }));
    }

    /// Starts flashing the gang zone for a specific player.
    #[must_use]
    pub fn flash_for_player(&self, player: &Player, colour: Colour) -> bool {
        functions::GangZone_FlashForPlayer(player, self, colour.rgba())
    }

    /// Starts flashing the gang zone for all players.
    #[must_use]
    pub fn flash_for_all(&self, colour: Colour) -> bool {
        functions::GangZone_FlashForAll(self, colour.rgba())
    }

    /// Stops flashing the gang zone for a specific player.
    #[must_use]
    pub fn stop_flash_for_player(&self, player: &Player) -> bool {
        functions::GangZone_StopFlashForPlayer(player, self)
    }

    /// Stops flashing the gang zone for all players.
    #[must_use]
    pub fn stop_flash_for_all(&self) -> bool {
        functions::GangZone_StopFlashForAll(self)
    }

    /// Returns `true` if `player` is currently inside this zone.
    #[must_use]
    pub fn is_player_in_gang_zone(&self, player: &Player) -> bool {
        functions::GangZone_IsPlayerIn(player, self)
    }

    /// Returns `true` if this zone is visible to `player`.
    #[must_use]
    pub fn is_visible_for_player(&self, player: &Player) -> bool {
        functions::GangZone_IsVisibleForPlayer(player, self)
    }

    /// Returns the zone's display colour for `player`.
    #[must_use]
    pub fn get_color_for_player(&self, player: &Player) -> i32 {
        functions::GangZone_GetColorForPlayer(player, self)
    }

    /// Returns the zone's flashing colour for `player`.
    #[must_use]
    pub fn get_flash_color_for_player(&self, player: &Player) -> i32 {
        functions::GangZone_GetFlashColorForPlayer(player, self)
    }

    /// Returns `true` if this zone is flashing for `player`.
    #[must_use]
    pub fn is_flashing_for_player(&self, player: &Player) -> bool {
        functions::GangZone_IsFlashingForPlayer(player, self)
    }

    /// Returns the zone's bounding coordinates.
    #[must_use]
    pub fn get_pos(&self) -> GangZonePos {
        let mut pos = GangZonePos::default();
        functions::GangZone_GetPos(
            self,
            &mut pos.min.x,
            &mut pos.min.y,
            &mut pos.max.x,
            &mut pos.max.y,
        );
        pos
    }

    /// Enables or disables enter/leave callbacks for this zone.
    #[must_use]
    pub fn use_check(&self, enable: bool) -> bool {
        functions::GangZone_UseCheck(self, enable)
    }

    /// Returns the zone's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::GangZone_GetID(self)
    }

    /// Looks up a `GangZone` handle by numeric ID.
    #[must_use]
    pub fn from_id(gangzoneid: i32) -> Option<GangZone> {
        functions::GangZone_FromID(gangzoneid)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let gangzone_id = self.get_id();
        queue_api_call(Box::new(move || {
            let gangzone = if let Some(gangzone) = Self::from_id(gangzone_id) {
                gangzone
            } else {
                log::error!("gangzone with id={gangzone_id} not found");
                return;
            };
            callback(gangzone);
        }));
    }
}
