use omprs::types::colour::Colour;

// ค่าคงที่ต่างๆ ที่ใช้แชร์ข้ามโมดูลทั้งหมด (Shared Kernel)
pub fn color_error() -> Colour {
    Colour::from_rgba(0xFF0000FF)
}
pub fn color_success() -> Colour {
    Colour::from_rgba(0x00FF00FF)
}
pub fn color_info() -> Colour {
    Colour::from_rgba(0x33CCFFFF)
}
pub fn color_white() -> Colour {
    Colour::from_rgba(0xFFFFFFFF)
}

pub const DEFAULT_MONEY: i32 = 5000;
