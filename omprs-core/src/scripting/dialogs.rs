pub mod events;
pub mod functions;
pub use functions::load_functions;

/// ประเภทดีไซน์ที่สามารถแสดงผลได้ใน Dialog (`MsgBox`, Input, List ฯลฯ)
/// <https://www.open.mp/docs/scripting/resources/dialogstyles>
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum DialogStyle {
    #[default]
    MsgBox = 0,
    Input,
    List,
    Password,
    TabList,
    TablistHeaders,
}

/// การตอบสนองหรือสถานะของปุ่มที่ผู้เล่นกดเมื่อมีแท็บโต้ตอบ (Dialog Response)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum DialogResponse {
    /// กดปุ่มฝั่งขวา (โดยปกติจะเป็นปุ่มปฏิเสธ / ยกเลิก)
    #[default]
    Right = 0,
    /// กดปุ่มฝั่งซ้าย (โดยปกติจะเป็นปุ่มตกลง / ยอมรับ)
    Left,
}
