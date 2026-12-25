//! Player class selection metadata and spawn helpers.

pub mod events;
pub mod functions;
use crate::{players::WeaponSlots, types::vector::Vector3};
pub use functions::{Class_Add as Class_Create, load_functions};
use std::ffi::c_void;

/// Spawn configuration for a selectable player class.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerClass {
    /// Team ID assigned to this class.
    pub team: u8,
    /// Character skin ID.
    pub skin: i32,
    /// Spawn world coordinates.
    pub spawn: Vector3,
    /// Initial facing angle in degrees.
    pub angle: f32,
    /// Default weapons granted on spawn.
    pub weapons: WeaponSlots,
}

pub struct Class {
    handle: *const c_void,
}

impl Class {
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Class { handle }
    }

    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn from_id(classid: i32) -> Option<Class> {
        functions::Class_FromID(classid)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Class_GetID(self)
    }

    #[must_use]
    pub fn add(
        team: u8,
        skin: i32,
        spawn: Vector3,
        angle: f32,
        weapon: WeaponSlots,
    ) -> Option<Class> {
        let mut id = 0;
        functions::Class_Add(
            team,
            skin,
            spawn.x,
            spawn.y,
            spawn.z,
            angle,
            weapon[0].id as u8,
            weapon[0].ammo,
            weapon[1].id as u8,
            weapon[1].ammo,
            weapon[2].id as u8,
            weapon[2].ammo,
            &mut id,
        )
    }

    #[must_use]
    pub fn count(&self) -> i32 {
        functions::Class_Count()
    }

    #[must_use]
    pub fn getdata(&self) -> PlayerClass {
        let mut data = PlayerClass::default();
        let (mut weapon1, mut ammo1, mut weapon2, mut ammo2, mut weapon3, mut ammo3): (
            u8,
            u32,
            u8,
            u32,
            u8,
            u32,
        ) = (0, 0, 0, 0, 0, 0);
        functions::Class_GetData(
            self,
            &mut data.team,
            &mut data.skin,
            &mut data.spawn.x,
            &mut data.spawn.y,
            &mut data.spawn.z,
            &mut data.angle,
            &mut weapon1,
            &mut ammo1,
            &mut weapon2,
            &mut ammo2,
            &mut weapon3,
            &mut ammo3,
        );
        data.weapons[0].id = num_traits::FromPrimitive::from_u8(weapon1).unwrap_or_default();
        data.weapons[0].ammo = ammo1;
        data.weapons[1].id = num_traits::FromPrimitive::from_u8(weapon2).unwrap_or_default();
        data.weapons[1].ammo = ammo2;
        data.weapons[2].id = num_traits::FromPrimitive::from_u8(weapon3).unwrap_or_default();
        data.weapons[2].ammo = ammo3;
        data
    }

    #[must_use]
    pub fn edit(&self, data: PlayerClass) -> bool {
        functions::Class_Edit(
            self,
            data.team,
            data.skin,
            data.spawn.x,
            data.spawn.y,
            data.spawn.z,
            data.angle,
            data.weapons[0].id,
            data.weapons[0].ammo,
            data.weapons[1].id,
            data.weapons[1].ammo,
            data.weapons[2].id,
            data.weapons[2].ammo,
        )
    }
}
