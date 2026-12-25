//! Player-related enums, bitflags, and C-ABI data structs.

use crate::dialogs::DialogStyle;
use crate::types::staticarray::StaticArray;
use crate::types::vector::Vector3;

/// Map icon display style.
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum MapIconStyle {
    Local,
    Global,
    LocalCheckpoint,
    GlobalCheckpoint,
}

/// SA-MP / open.mp client version identifier.
#[repr(u8)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ClientVersion {
    Samp037,
    Samp03dl,
    Openmp,
}

/// Camera interpolation/cut mode.
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerCameraCutType {
    Cut,
    Move,
}

/// Result returned when attempting to rename a player.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerNameStatus {
    /// Name changed successfully.
    Updated,
    /// Requested name is already in use.
    Taken,
    /// Requested name contains invalid characters or length.
    Invalid,
}

impl From<i32> for PlayerNameStatus {
    fn from(value: i32) -> Self {
        match value {
            0 => PlayerNameStatus::Updated,
            1 => PlayerNameStatus::Taken,
            _ => PlayerNameStatus::Invalid,
        }
    }
}

/// Synchronization mode for player animations.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerAnimationSyncType {
    /// Visible only to the target player; not synced to others.
    NoSync,
    Sync,
    /// Synced only to streamed-in observers, not the player themselves.
    SyncOthers,
}

/// Weapon ID and ammo count stored in a weapon slot.
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct WeaponSlotData {
    /// Weapon identifier.
    pub id: PlayerWeapon,
    /// Ammunition count.
    pub ammo: u32,
}

impl WeaponSlotData {
    #[must_use]
    pub fn new(id: PlayerWeapon, ammo: u32) -> Self {
        Self { id, ammo }
    }
}

/// Player animation index and playback flags.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerAnimationData {
    pub id: u16,
    /// Animation flags.
    /// `FREEZE_FLAG` -> 0b0000000000000100
    /// `LOCK_X_FLAG` -> 0b0010000000000
    /// `LOCK_Y_FLAG` -> 0b0001000000000
    /// `LOOP_FLAG` -> 0b0000100000000
    pub flags: u16,
}

/// Melee fighting style.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerFightingStyle {
    Normal = 4,
    Boxing = 5,
    KungFu = 6,
    KneeHead = 7,
    GrabKick = 15,
    Elbow = 16,
}

/// Current player gameplay state.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerState {
    None = 0,
    OnFoot = 1,
    Driver = 2,
    Passenger = 3,
    ExitVehicle = 4,
    EnterVehicleDriver = 5,
    EnterVehiclePassenger = 6,
    Wasted = 7,
    Spawned = 8,
    Spectating = 9,
}

impl From<i32> for PlayerState {
    fn from(value: i32) -> Self {
        match value {
            1 => PlayerState::OnFoot,
            2 => PlayerState::Driver,
            3 => PlayerState::Passenger,
            4 => PlayerState::ExitVehicle,
            5 => PlayerState::EnterVehicleDriver,
            6 => PlayerState::EnterVehiclePassenger,
            7 => PlayerState::Wasted,
            8 => PlayerState::Spawned,
            9 => PlayerState::Spectating,
            _ => PlayerState::None,
        }
    }
}

/// Weapon skill category.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerWeaponSkill {
    Pistol,
    SilencedPistol,
    DesertEagle,
    Shotgun,
    SawnOff,
    Spas12,
    Uzi,
    Mp5,
    Ak47,
    M4,
    Sniper,
}

/// Built-in player special actions.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerSpecialAction {
    /// Clears any active special action.
    None,
    /// Indicates the player is ducking/crouching.
    Duck,
    /// Equips and enables the jetpack.
    Jetpack,
    /// Indicates the player is entering a vehicle.
    EnterVehicle,
    /// Indicates the player is exiting a vehicle.
    ExitVehicle,
    /// Dance style 1.
    Dance1,
    /// Dance style 2.
    Dance2,
    /// Dance style 3.
    Dance3,
    /// Dance style 4.
    Dance4,
    /// Raises both hands up.
    HandsUp = 10,
    /// Uses a mobile phone.
    Cellphone,
    /// Indicates the player is sitting.
    Sitting,
    /// Stops using the mobile phone.
    StopCellphone,
    /// Holds a beer bottle (increases drunk level when used).
    Beer = 20,
    /// Holds a cigar.
    Smoke,
    /// Holds a wine bottle (increases drunk level when used).
    Wine,
    /// Holds a Sprunk can.
    Sprunk,
    /// Handcuffs the player behind their back (unsupported on CJ skin).
    Cuffed,
    /// Carries an object, disabling sprint/jump/punch (unsupported on CJ skin).
    Carry,
    /// Plays the urinating animation.
    Pissing = 68,
}

/// Player surfing attachment data.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerSurfingData {
    pub surftype: i32,
    pub id: i32,
    pub offset: Vector3,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerKeyData {
    pub keys: u32,
    pub up_down: i16,
    pub left_right: i16,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, Default)]
pub struct PlayerBulletData {
    pub origin: Vector3,
    pub hit_pos: Vector3,
    pub offset: Vector3,
    pub weapon: PlayerWeapon,
    pub hit_type: PlayerBulletHitType,
    pub hit_id: u16,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, Default)]
pub enum PlayerBulletHitType {
    #[default]
    None,
    Player = 1,
    Vehicle = 2,
    Object = 3,
    PlayerObject = 4,
}

#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum SpectateType {
    None,
    Vehicle,
    Player,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerSpectateData {
    pub spectating: bool,
    pub spectate_id: i32,
    pub spectate_type: SpectateType,
}

#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerSpectateMode {
    Normal = 1,
    Fixed,
    Side,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerAimData {
    pub cam_front_vector: Vector3,
    pub cam_pos: Vector3,
    pub aim_z: f32,
    pub cam_zoom: f32,
    pub aspect_ratio: f32,
    pub weapon_state: PlayerWeaponState,
    pub cam_mode: u8,
}

#[repr(C)]
#[derive(PartialEq, Clone, Debug, Default)]
pub struct DialogData {
    pub id: i32,
    pub style: DialogStyle,
    pub title: String,
    pub body: String,
    pub button1: String,
    pub button2: String,
}

#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerWeaponState {
    Unknown = -1,
    NoBullets,
    LastBullet,
    MoreBullets,
    Reloading,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum BodyPart {
    #[default]
    Torso = 3,
    Groin,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    Head,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum PlayerClickSource {
    #[default]
    Scoreboard,
}

pub type WeaponSlots = StaticArray<WeaponSlotData, 13>;

#[repr(u8)]
#[derive(PartialEq, Copy, Clone, Default, Debug, num_derive::FromPrimitive)]
pub enum PlayerWeapon {
    #[default]
    Fist,
    BrassKnuckle,
    GolfClub,
    NiteStick,
    Knife,
    Bat,
    Shovel,
    PoolStick,
    Katana,
    Chainsaw,
    Dildo,
    Dildo2,
    Vibrator,
    Vibrator2,
    Flower,
    Cane,
    Grenade,
    Teargas,
    Moltov,
    Colt45 = 22,
    Silenced,
    Deagle,
    Shotgun,
    Sawedoff,
    Shotgspa,
    UZI,
    MP5,
    AK47,
    M4,
    TEC9,
    Rifle,
    Sniper,
    RocketLauncher,
    HeatSeeker,
    FlameThrower,
    Minigun,
    Satchel,
    Bomb,
    SprayCan,
    FireExtinguisher,
    Camera,
    NightVisGoggles,
    ThermalGoggles,
    Parachute,
    Vehicle = 49,
    Heliblades,
    Explosion,
    Drown = 53,
    Collision,
    End,
    Connect = 200,
    Disconnect,
    Suicide = 255,
}

/// Bitflag constants for tracked player input keys.
pub mod PlayerKeys {
    pub const ACTION: u32 = 1;
    pub const CROUCH: u32 = 2;
    pub const FIRE: u32 = 4;
    pub const SPRINT: u32 = 8;
    pub const SECONDARY_ATTACK: u32 = 16;
    pub const JUMP: u32 = 32;
    pub const LOOK_RIGHT: u32 = 64;
    pub const HANDBRAKE: u32 = 128;
    pub const LOOK_LEFT: u32 = 256;
    pub const SUBMISSION: u32 = 512;
    pub const LOOK_BEHIND: u32 = 512;
    pub const WALK: u32 = 1024;
    pub const ANALOG_UP: u32 = 2048;
    pub const ANALOG_DOWN: u32 = 4096;
    pub const ANALOG_LEFT: u32 = 8192;
    pub const ANALOG_RIGHT: u32 = 16384;
    pub const YES: u32 = 65536;
    pub const NO: u32 = 131072;
    pub const CTRL_BACK: u32 = 262144;
    pub const UP: i32 = -128;
    pub const DOWN: i32 = 128;
    pub const LEFT: i32 = -128;
    pub const RIGHT: i32 = 128;
}

#[cfg(test)]
mod tests {
    use super::{BodyPart, PlayerClickSource, PlayerState, PlayerWeapon};
    use num_traits::FromPrimitive;

    #[test]
    fn body_part_valid_and_invalid_values() {
        assert_eq!(BodyPart::from_i32(3), Some(BodyPart::Torso));
        assert_eq!(BodyPart::from_i32(9), Some(BodyPart::Head));
        assert_eq!(BodyPart::from_i32(0).unwrap_or_default(), BodyPart::Torso);
        assert_eq!(BodyPart::from_i32(99).unwrap_or_default(), BodyPart::Torso);
    }

    #[test]
    fn player_click_source_invalid_defaults() {
        assert_eq!(
            PlayerClickSource::from_i32(0),
            Some(PlayerClickSource::Scoreboard)
        );
        assert_eq!(
            PlayerClickSource::from_i32(42).unwrap_or_default(),
            PlayerClickSource::Scoreboard
        );
    }

    #[test]
    fn player_weapon_and_state_invalid_defaults() {
        assert_eq!(
            PlayerWeapon::from_i32(999).unwrap_or_default(),
            PlayerWeapon::Fist
        );
        assert_eq!(PlayerState::from(999), PlayerState::from(0));
    }
}
