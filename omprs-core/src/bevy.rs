//! ระบบการเชื่อมต่อและส่งผ่านเหตุการณ์ Bevy (Bevy Event Bridge & Dispatcher)
//!
//! ทำหน้าที่แปลงเหตุการณ์ระดับล่าง (FFI Callbacks) จากเซิร์ฟเวอร์ open.mp
//! ไปเป็นเหตุการณ์ของ Bevy ECS Event ที่ปลอดภัย ปราศจากพอยน์เตอร์ที่ไม่ปลอดภัย (Raw Pointers)
//! และทำงานร่วมกับ Observers ของ Bevy ได้อย่างเป็นระบบ

pub mod dispatch;
pub mod events;

pub use dispatch::BevyEventDispatcher;
pub use events::*;

use crate::actors::Actor;
use crate::gangzones::GangZone;
use crate::npc::NPC;
use crate::objects::{Object, PlayerObject};
use crate::pickups::Pickup;
use crate::players::Player;
use crate::textdraws::{PlayerTextDraw, TextDraw};
use crate::vehicles::Vehicle;
use bevy_ecs::event::Event;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone)]
pub struct EventReturn<T>(Arc<Mutex<T>>);

impl<T> std::fmt::Debug for EventReturn<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventReturn").finish()
    }
}

impl<T: Copy> EventReturn<T> {
    pub fn new(val: T) -> Self {
        Self(Arc::new(Mutex::new(val)))
    }
    pub fn get(&self) -> T {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn set(&self, val: T) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = val;
    }
}

// SAFETY: Bevy ECS requires `Component` and `Event` types to implement `Send + Sync`.
// `omprs` disables Bevy's multi-threaded scheduler (`default-features = false`) and executes
// all callbacks and systems strictly on the single-threaded open.mp main loop.
// These C++ handle wrappers must never be sent to or dereferenced from another thread.
unsafe impl Send for Player {}
unsafe impl Sync for Player {}
impl bevy_ecs::component::Component for Player {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Vehicle {}
unsafe impl Sync for Vehicle {}
impl bevy_ecs::component::Component for Vehicle {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Actor {}
unsafe impl Sync for Actor {}
impl bevy_ecs::component::Component for Actor {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for NPC {}
unsafe impl Sync for NPC {}
impl bevy_ecs::component::Component for NPC {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Object {}
unsafe impl Sync for Object {}
impl bevy_ecs::component::Component for Object {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for PlayerObject {}
unsafe impl Sync for PlayerObject {}
impl bevy_ecs::component::Component for PlayerObject {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}

// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for Pickup {}
unsafe impl Sync for Pickup {}
impl bevy_ecs::component::Component for Pickup {
    const STORAGE_TYPE: bevy_ecs::component::StorageType = bevy_ecs::component::StorageType::Table;
    type Mutability = bevy_ecs::component::Mutable;
}
// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for TextDraw {}
unsafe impl Sync for TextDraw {}
// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for PlayerTextDraw {}
unsafe impl Sync for PlayerTextDraw {}
// SAFETY: Same single-threaded open.mp main-loop invariant documented above.
unsafe impl Send for GangZone {}
unsafe impl Sync for GangZone {}


/// ตัวจัดการเหตุการณ์และส่งต่อเข้าสู่ระบบ Bevy App (Event Dispatcher)
/// ส่งข้อมูลเหตุการณ์ Event เข้าสู่ Bevy App World
#[inline]
pub(crate) fn trigger_event<E: Event>(event: E)
where
    for<'a> <E as Event>::Trigger<'a>: std::default::Default,
{
    crate::runtime::BEVY_APP.with_borrow_mut(|app_opt| {
        if let Some(app) = app_opt.as_mut() {
            app.world_mut().trigger(event);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::EventReturn;

    #[test]
    fn event_return_clone_shares_state() {
        let ret = EventReturn::new(true);
        let cloned = ret.clone();
        assert!(ret.get());
        cloned.set(false);
        assert!(!ret.get());
    }
}
