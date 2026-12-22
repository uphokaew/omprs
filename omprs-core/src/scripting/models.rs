pub mod events;
pub mod functions;
pub use functions::load_functions;
/// ประเภทของไฟล์โมเดลที่ต้องการให้ไคลเอนต์โหลด (Model Download Type)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum ModelDownloadType {
    /// ไม่ดาวน์โหลดอะไร
    #[default]
    NONE = 0,
    /// ไฟล์รูปร่างโมเดล (.dff)
    DFF = 1,
    /// ไฟล์ลวดลายพื้นผิว (.txd)
    TXD = 2,
}
