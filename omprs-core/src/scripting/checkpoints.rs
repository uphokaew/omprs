use crate::types::vector::Vector3;

pub mod events;
pub mod functions;

pub use functions::load_functions;

/// ประเภทของจุดเช็คพอยท์สนามแข่ง (Race Checkpoints) ที่ปรากฏบนเรดาร์และจอเกม
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum RaceCheckpointType {
    /// โหมดปกติ (จำเป็นตั้งเป้าไปที่ตำแหน่งถัดไป มิฉะนั้นจะโชว์ว่าถึงเส้นชัยแล้ว)
    Normal = 0,
    /// ธงตราหมากรุก (Finish Checkpoint) ที่จะไม่ดึงลูกศรชี้ล่วงหน้า
    Finish,
    /// สี่เหลี่ยมว่างเปล่าไร้รูปวงกลมด้านใน
    Nothing,
    /// ห่วงลอยฟ้าสำหรับเครื่องบิน/เฮลิคอปเตอร์ (ปกติ)
    AirNormal,
    /// ห่วงลอยฟ้าเส้นชัย (Finish Air Checkpoint)
    AirFinish,
    /// ห่วงหมุนรอบค้างไว้ (Air: หมุนและหยุด)
    AirOne,
    /// ห่วงเพิ่มลดขนาดลวงตา (Air: สร้างกระเพื่อม)
    AirTwo,
    /// ห่วงสวิงขยับลงและยกขึ้น (Air: Swings down and up)
    AirThree,
    /// ห่วงสวิงขยับขึ้นและทิ้งตัว (Air: Swings up and down)
    AirFour,
    /// ไม่ใช้งาน/ลบเช็คพอยท์
    None,
}

/// โครงสร้างข้อมูลชั่วคราวจัดเก็บพิกัดของจุดเช็คพอยท์แข่ง (Race Checkpoint)
pub struct PlayerRaceCheckPointData {
    /// จุดพิกัดตำแหน่งเช็คพอยท์หลัก
    pub center_pos: Vector3,
    /// จุดพิกัดถัดไปเพื่อสั่งลูกศรชี้เป้า
    pub next_pos: Vector3,
    /// รัศมีพื้นที่ขนาดความกว้าง
    pub radius: f32,
}

impl PlayerRaceCheckPointData {
    #[must_use]
    pub fn new(center_pos: Vector3, next_pos: Vector3, radius: f32) -> Self {
        Self {
            center_pos,
            next_pos,
            radius,
        }
    }
}

/// ข้อมูลโครงสร้างจุดเช็คพอยท์มาตรฐานทรงกระบอกแสงสีแดง (Standard Checkpoint)
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerCheckPointData {
    /// จุดพิกัดตำแหน่งกระบอกเช็คพอยท์ตกกระทบพื้น (`center_pos`)
    pub center_pos: Vector3,
    /// ขนาดความกว้างของวงกลม
    pub radius: f32,
}

impl PlayerCheckPointData {
    #[must_use]
    pub fn new(center_pos: Vector3, radius: f32) -> Self {
        Self { center_pos, radius }
    }
}
