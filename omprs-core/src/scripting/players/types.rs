//! ชนิดข้อมูลและ Enum ที่เกี่ยวข้องกับผู้เล่น (Player Types & Enums)

use crate::types::staticarray::StaticArray;
use crate::dialogs::DialogStyle;
use crate::types::vector::Vector3;

/// สไตล์รูปแบบไอคอนแผนที่
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum MapIconStyle {
    Local,
    Global,
    LocalCheckpoint,
    GlobalCheckpoint,
}

/// ตัวเกมและซอฟต์แวร์ Client Versions
#[repr(u8)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ClientVersion {
    Samp037,
    Samp03dl,
    Openmp,
}

/// รูปแบบการตวัดทิศทางกล้องของผู้เล่น
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerCameraCutType {
    Cut,
    Move,
}

/// สถานะการตอบกลับเมื่อพยายามเปลี่ยนป้ายชื่อของเพลเยอร์
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerNameStatus {
    /// เปลี่ยนสำเร็จ ไม่มีคนซ้ำ
    Updated,
    /// ชื่อนี้มีคนใช้งานเล่นอยู่ในเซิร์ฟเวอร์ก่อนแล้ว
    Taken,
    /// ไวยากรณ์ของป้ายชื่อไม่รองรับ (อาจมีอักขระพิเศษเกินรูปแบบที่กำหนด)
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

/// โหมดการซิงโครไนซ์รูปแบบภาพเคลื่อนไหวแอนิเมชัน
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerAnimationSyncType {
    /// เห็นเฉพาะตน ไม่ซิงค์ไปยังหน้าจอผู้เล่นใดเลย
    NoSync,
    Sync,
    /// จะไม่ทำงานบนร่างผู้เล่นที่โดนใส่เอง แต่จะบังคับใช้เฉพาะกับทุกคนในระยะรัศมีสตรีมมิ่งที่มองเห็น (คล้ายบอททำแอนิเมชัน)
    SyncOthers,
}

/// รายละเอียดบรรจุกระสุนพร้อมปืนในสล็อตอาวุธ
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct WeaponSlotData {
    /// หมายเลขชิดปืนอ้างอิง
    pub id: PlayerWeapon,
    /// จำนวนกระสุนสำรอง
    pub ammo: u32,
}

impl WeaponSlotData {
    #[must_use]
    pub fn new(id: PlayerWeapon, ammo: u32) -> Self {
        Self { id, ammo }
    }
}

/// ตัวอ้างอิงดัชนีภาพเคลื่อนไหวและท่าทางการออกท่วงท่า
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerAnimationData {
    pub id: u16,
    /// ธงเซ็ตภาพลักษณ์ของการประมวลเล่น Animation
    /// `FREEZE_FLAG` -> 0b0000000000000100
    /// `LOCK_X_FLAG` -> 0b0010000000000
    /// `LOCK_Y_FLAG` -> 0b0001000000000
    /// `LOOP_FLAG` -> 0b0000100000000
    pub flags: u16,
}

/// สกิลและชั้นเชิงการต่อสู้เตะต่อยมือเปล่า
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

/// สภาวะลักษณาการของผู้เล่น (Player State)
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

/// ระดับพัฒนาการในการจับยิงอาวุธยุทโธปกรณ์ต่างๆ ของตัวละคร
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

/// รายการแอคชันการกระทำพิเศษทั้งหมดของผู้เล่น (Special Actions)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerSpecialAction {
    /// ล้างและยกเลิกแอ็กชันพิเศษทั้งหมด
    None,
    /// ตรวจจับว่าผู้เล่นยืนย่อเข่า (Crouch) อยู่หรือไม่
    Duck,
    /// สวมใส่และบินด้วย Jetpack
    Jetpack,
    /// ตรวจจับว่าผู้เล่นกำลังเล่นแอนิเมชันเปิดประตูขึ้นรถ
    EnterVehicle,
    /// ตรวจจับว่าผู้เล่นกำลังเล่นแอนิเมชันเปิดประตูลงจากรถ
    ExitVehicle,
    /// ออกลีลาท่าเต้นที่ 1
    Dance1,
    /// ออกลีลาท่าเต้นที่ 2
    Dance2,
    /// ออกลีลาท่าเต้นที่ 3
    Dance3,
    /// ออกลีลาท่าเต้นที่ 4
    Dance4,
    /// บังคับให้ผู้เล่นยกมือยอมจำนน (Hands Up)
    HandsUp = 10,
    /// เล่นท่าทางกำลังคุยโทรศัพท์มือถือ
    Cellphone,
    /// ตรวจจับผู้เล่นว่ากำลังนั่งอยู่หรือไม่
    Sitting,
    /// บังคับให้ผู้เล่นหยุดการใช้งานคุยโทรศัพท์มือถือ
    StopCellphone,
    /// ถือขวดเบียร์และเพิ่มระดับความเมา (Drunk Level) เมื่อใช้งาน
    Beer = 20,
    /// มอบซิการ์ให้ผู้เล่นคาบสูบ
    Smoke,
    /// ถือขวดไวน์เพื่อใช้ดื่มสร้างความเมา
    Wine,
    /// ถือขวดน้ำอัดลม Sprunk เพื่อใช้ดื่ม
    Sprunk,
    /// สั่งใส่กุญแจมือไพล่หลัง (ใช้ไม่ได้กับสกิน CJ)
    Cuffed,
    /// บังคับเล่นท่าทางกำลังแบกของ (Carrying) ทำให้ไม่สามารถวิ่ง กระโดด หรือต่อยได้ (ใช้ไม่ได้กับสกิน CJ)
    Carry,
    /// เล่นแอนิเมชันยืนปัสสาวะพร้อมเอฟเฟกต์ฉี่
    Pissing = 68,
}

/// ข้อมูลการทรงตัวยืนเหยียบเกาะบนหลังคารถ (Surfing)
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

/// ค่าคงที่ของปุ่มกดบนคีย์บอร์ดและจอยสติ๊กของผู้เล่นปรุงแต่ง (Player Keys)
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
