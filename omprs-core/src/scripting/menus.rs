pub mod events;
pub mod functions;

use std::ffi::c_void;

pub use functions::load_functions;

use crate::{players::Player, types::vector::Vector2};

pub struct Menu {
    handle: *const c_void,
}

impl Menu {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างเมนูโต้ตอบแบบดั้งเดิม (SA-MP Native Menu)
    #[must_use]
    pub fn create(
        title: &str,
        columns: u32,
        position: Vector2,
        column1_widthh: f32,
        column2_width: f32,
    ) -> Option<Menu> {
        let mut _id = 0;
        functions::Menu_Create(
            title,
            columns,
            position.x,
            position.y,
            column1_widthh,
            column2_width,
            &mut _id,
        )
    }

    /// สั่งลบเมนูและข้อมูลที่เกี่ยวข้องทั้งหมดทิ้ง
    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::Menu_Destroy(self)
    }

    /// เพิ่มตัวเลือกแถวไอเท็มใหม่ในคอลัมน์ของเมนู
    #[must_use]
    pub fn add_item(&self, column: u8, text: &str) -> i32 {
        functions::Menu_AddItem(self, column, text)
    }

    /// สั่งเขียนข้อความกำกับ (Caption) ให้หัวเรื่องของแต่ละคอลัมน์เมนู
    #[must_use]
    pub fn set_column_header(&self, column: u8, header_title: &str) -> bool {
        functions::Menu_SetColumnHeader(self, column, header_title)
    }

    /// โชว์หน้าต่างเมนูให้ผู้เล่นตามสั่ง
    #[must_use]
    pub fn show_for_player(&self, player: &Player) -> bool {
        functions::Menu_ShowForPlayer(self, player)
    }

    /// ซ่อนหรือปิดหน้าต่างเมนูของผู้เล่นคนนั้น
    #[must_use]
    pub fn hide_for_player(&self, player: &Player) -> bool {
        functions::Menu_HideForPlayer(self, player)
    }

    /// ปิดการใช้งานเมนูหลัก (คล้ายการล็อก Destroy แต่อาจเปิดขึ้นใหม่ได้)
    #[must_use]
    pub fn disable(&self) -> bool {
        functions::Menu_Disable(self)
    }

    /// ล็อกช่องเลือกแถว (Row) เป้าหมาย ไม่ให้กดเข้าไปได้อีก
    #[must_use]
    pub fn disable_row(&self, row: u8) -> bool {
        functions::Menu_DisableRow(self, row)
    }

    /// ตรวจสอบการรับเข้าว่าเมนูนี้โดนระงับใช้งานหรือไม่
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        functions::Menu_IsDisabled(self)
    }

    /// ลองตรวจสอบว่าแถวในเมนูที่เราสนใจ ใช้งานได้หรือไม่
    #[must_use]
    pub fn is_row_disabled(&self, row: i32) -> bool {
        functions::Menu_IsRowDisabled(self, row)
    }

    /// นำจำนวนคอลัมน์ที่เปิดใช้งาน (Active Columns) ประจำเมนูมาใช้งาน
    #[must_use]
    pub fn get_columns(&self) -> i32 {
        functions::Menu_GetColumns(self)
    }

    /// ทำการวัดจำนวนแถว (Rows) ที่ซ่อนในคอลัมน์
    #[must_use]
    pub fn get_items(&self, column: i32) -> i32 {
        functions::Menu_GetItems(self, column)
    }

    /// สืบค้นจุดตำแหน่งบรรยากาศที่เก็บของเมนู
    #[must_use]
    pub fn get_pos(&self) -> Vector2 {
        let mut pos = Vector2::default();
        functions::Menu_GetPos(self, &mut pos.x, &mut pos.y);
        pos
    }

    /// ดูระยะความห่างความยาวระหว่าง 2 คอลัมน์ที่แสดงออกบนจอ
    #[must_use]
    pub fn get_column_width(&self) -> (f32, f32) {
        let (mut column1_width, mut column2_width) = (0.0, 0.0);
        functions::Menu_GetColumnWidth(self, &mut column1_width, &mut column2_width);
        (column1_width, column2_width)
    }

    /// สะบัดข้อความหัวเรื่อง (Caption) ประจำคอลัมน์
    #[must_use]
    pub fn get_column_header(&self, column: i32) -> String {
        let mut header = String::new();
        functions::Menu_GetColumnHeader(self, column, &mut header, 32);
        header
    }

    /// ค้นหาคำอธิบายประจำแถว หรือข้อความปุ่มสั่ง
    #[must_use]
    pub fn get_item(&self, column: i32, row: i32) -> String {
        let mut title = String::new();
        functions::Menu_GetItem(self, column, row, &mut title, 32);
        title
    }

    /// ดึงตัวเลขรหัสไอดีจำเพาะของเมนู
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Menu_GetID(self)
    }

    /// เชื่อมต่อ Instance ของ Menu ผ่านรหัสไอดี
    #[must_use]
    pub fn from_id(id: i32) -> Option<Menu> {
        functions::Menu_FromID(id)
    }
}
