//! Safe wrapper for open.mp static actors.
//!
//! Provides creation, positioning, animation, health, skin, and virtual-world helpers.

pub mod events;
pub mod functions;

use crate::players::Player;
use crate::runtime::queue_api_call;
use crate::types::animationdata::AnimationData;
use crate::types::vector::Vector3;

pub use functions::load_functions;
use std::ffi::c_void;

pub struct Actor {
    handle: *const c_void,
}

impl Actor {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// Creates a static actor in the world.
    /// Actors resemble NPCs but do not connect as clients or consume player slots.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let actor = Actor::create(280, Vector3::new(0.0, 0.0, 3.0), 90.0);
    /// ```
    #[must_use]
    pub fn create_actor(skin: i32, pos: Vector3, angle: f32) -> Option<Actor> {
        let mut _id: i32 = 0;
        functions::Actor_Create(skin, pos.x, pos.y, pos.z, angle, &mut _id)
    }

    /// Destroys the actor.
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(move |actor| {
            functions::Actor_Destroy(&actor);
        }));
    }

    /// Returns `true` if this actor is streamed in for `player`.
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::Actor_IsStreamedInFor(self, player)
    }

    /// Sets the actor's virtual world.
    #[must_use]
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::Actor_SetVirtualWorld(self, virtual_world)
    }

    /// Returns the actor's current virtual world.
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Actor_GetVirtualWorld(self)
    }

    /// Plays an animation on the actor.
    #[must_use]
    pub fn apply_animation(&self, animation_data: AnimationData) -> bool {
        functions::Actor_ApplyAnimation(
            self,
            &animation_data.get_animation_library(),
            &animation_data.get_name(),
            animation_data.delta,
            animation_data.looping,
            animation_data.lock_x,
            animation_data.lock_y,
            animation_data.freeze,
            animation_data.time,
        )
    }

    /// Clears all active animations on the actor.
    #[must_use]
    pub fn clear_animations(&self) -> bool {
        functions::Actor_ClearAnimations(self)
    }

    /// Sets the actor's world position.
    pub fn set_pos(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |actor| {
            functions::Actor_SetPos(&actor, pos.x, pos.y, pos.z);
        }));
    }

    /// Returns the actor's current world position.
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut position = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Actor_GetPos(self, &mut position.x, &mut position.y, &mut position.z);
        position
    }

    /// Sets the actor's facing angle in degrees.
    #[must_use]
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::Actor_SetFacingAngle(self, angle)
    }

    /// Returns the actor's facing angle in degrees.
    #[must_use]
    pub fn get_facing_angle(&self) -> f32 {
        functions::Actor_GetFacingAngle(self)
    }

    /// Sets the actor's health.
    pub fn set_health(&self, health: f32) {
        self.defer_api_call(Box::new(move |actor| {
            functions::Actor_SetHealth(&actor, health);
        }));
    }

    /// Returns the actor's current health.
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::Actor_GetHealth(self)
    }

    /// Enables or disables invulnerability for the actor.
    #[must_use]
    pub fn set_invulnerable(&self, invulnerable: bool) -> bool {
        functions::Actor_SetInvulnerable(self, invulnerable)
    }

    /// Returns `true` if the actor is invulnerable.
    #[must_use]
    pub fn is_invulnerable(&self) -> bool {
        functions::Actor_IsInvulnerable(self)
    }

    /// Sets the actor's skin ID.
    #[must_use]
    pub fn set_skin(&self, skin: i32) -> bool {
        functions::Actor_SetSkin(self, skin)
    }

    /// Returns the actor's current skin ID.
    #[must_use]
    pub fn get_skin(&self) -> i32 {
        functions::Actor_GetSkin(self)
    }

    /// Returns the animation currently playing on the actor.
    #[must_use]
    pub fn get_animation(&self) -> AnimationData {
        let (
            mut animation_library,
            mut animation_name,
            mut delta,
            mut animloop,
            mut lock_x,
            mut lock_y,
            mut freeze,
            mut time,
        ) = Default::default();
        functions::Actor_GetAnimation(
            self,
            &mut animation_library,
            16,
            &mut animation_name,
            24,
            &mut delta,
            &mut animloop,
            &mut lock_x,
            &mut lock_y,
            &mut freeze,
            &mut time,
        );
        AnimationData::new(
            delta,
            animloop,
            lock_x,
            lock_y,
            freeze,
            time,
            &animation_library,
            &animation_name,
        )
    }

    /// Returns the actor's initial spawn data.
    #[must_use]
    pub fn get_spawn_info(&self) -> ActorSpawnData {
        let mut spawn_data = ActorSpawnData::default();
        functions::Actor_GetSpawnInfo(
            self,
            &mut spawn_data.position.x,
            &mut spawn_data.position.y,
            &mut spawn_data.position.z,
            &mut spawn_data.facing_angle,
            &mut spawn_data.skin,
        );
        spawn_data
    }

    /// Returns the actor's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Actor_GetID(self)
    }

    /// Looks up an actor handle by numeric ID.
    #[must_use]
    pub fn from_id(actorid: i32) -> Option<Actor> {
        functions::Actor_FromID(actorid)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let actor_id = self.get_id();
        queue_api_call(Box::new(move || {
            let actor = if let Some(actor) = Self::from_id(actor_id) {
                actor
            } else {
                log::error!("actor with id={actor_id} not found");
                return;
            };
            callback(actor);
        }));
    }
}

/// Initial spawn configuration for an actor.
#[derive(Copy, Clone, Debug, Default)]
#[repr(C)]
pub struct ActorSpawnData {
    pub position: Vector3,
    pub facing_angle: f32,
    pub skin: i32,
}
