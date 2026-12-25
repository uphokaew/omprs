//! Safe wrapper for open.mp pickups.
//!
//! Supports dynamic and static pickups, streaming checks, models, and virtual worlds.

use std::ffi::c_void;

pub mod events;
pub mod functions;

use crate::{players::Player, runtime::queue_api_call, types::vector::Vector3};
pub use functions::load_functions;

pub struct Pickup {
    handle: *const c_void,
}

#[deny(non_snake_case)]
impl Pickup {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// Creates a dynamic pickup and returns its handle.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let pickup = Pickup::create(1240, 2, Vector3::new(0.0, 0.0, 3.0), 0);
    /// ```
    #[must_use]
    pub fn create(
        model: i32,
        pickup_type: i32,
        position: Vector3,
        virtual_world: i32,
    ) -> Option<Pickup> {
        let mut _id = -1;
        functions::Pickup_Create(
            model,
            pickup_type,
            position.x,
            position.y,
            position.z,
            virtual_world,
            &mut _id,
        )
    }

    /// Adds a static pickup to the world.
    #[must_use]
    pub fn create_static(
        model: i32,
        pickup_type: i32,
        position: Vector3,
        virtual_world: i32,
    ) -> bool {
        functions::Pickup_AddStatic(
            model,
            pickup_type,
            position.x,
            position.y,
            position.z,
            virtual_world,
        )
    }

    /// Destroys a pickup created with `create`.
    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::Pickup_Destroy(self)
    }

    /// Returns `true` if the pickup is streamed in for `player`.
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::Pickup_IsStreamedIn(player, self)
    }

    /// Returns the pickup's world position.
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Pickup_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Returns the pickup's 3D model ID.
    #[must_use]
    pub fn get_model(&self) -> i32 {
        functions::Pickup_GetModel(self)
    }

    /// Returns the pickup's respawn/behaviour type ID.
    #[must_use]
    pub fn get_type(&self) -> i32 {
        functions::Pickup_GetType(self)
    }

    /// Returns the pickup's virtual world.
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Pickup_GetVirtualWorld(self)
    }

    /// Sets the pickup's world position.
    pub fn set_pos(&self, pos: Vector3, update: bool) {
        self.defer_api_call(Box::new(move |pickup| {
            functions::Pickup_SetPos(&pickup, pos.x, pos.y, pos.z, update);
        }));
    }

    #[must_use]
    /// Sets the pickup's 3D model ID.
    pub fn set_model(&self, model: i32, update: bool) -> bool {
        functions::Pickup_SetModel(self, model, update)
    }

    /// Sets the pickup's behaviour type ID.
    #[must_use]
    pub fn set_type(&self, pickup_type: i32, update: bool) -> bool {
        functions::Pickup_SetType(self, pickup_type, update)
    }

    /// Sets the pickup's virtual world.
    #[must_use]
    pub fn set_virtual_world(&self, virtualworld: i32) -> bool {
        functions::Pickup_SetVirtualWorld(self, virtualworld)
    }

    /// Shows the pickup to a specific player.
    pub fn show_for_player(&self, player: &Player) {
        let player_id = player.get_id();
        self.defer_api_call(Box::new(move |pickup| {
            let player = if let Some(player) = Player::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            functions::Pickup_ShowForPlayer(&player, &pickup);
        }));
    }

    /// Hides the pickup from a specific player.
    #[must_use]
    pub fn hide_for_player(&self, player: &Player) -> bool {
        functions::Pickup_HideForPlayer(player, self)
    }

    /// Returns `true` if the pickup is hidden from `player`.
    #[must_use]
    pub fn is_hidden_for_player(&self, player: &Player) -> bool {
        functions::Pickup_IsHiddenForPlayer(player, self)
    }

    /// Returns the pickup's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Pickup_GetID(self)
    }

    /// Looks up a `Pickup` handle by numeric ID.
    #[must_use]
    pub fn get_from_id(pickupid: i32) -> Option<Pickup> {
        functions::Pickup_FromID(pickupid)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let pickup_id = self.get_id();
        queue_api_call(Box::new(move || {
            let pickup = if let Some(pickup) = Self::get_from_id(pickup_id) {
                pickup
            } else {
                log::error!("pickup with id={pickup_id} not found");
                return;
            };
            callback(pickup);
        }));
    }
}
