use std::ffi::c_void;

pub mod events;
pub mod functions;

use crate::{
    players::Player,
    types::colour::Colour,
    types::vector::{Vector2, Vector3},
};

pub use functions::load_functions;
pub struct TextDraw {
    handle: *const c_void,
}

#[deny(non_snake_case)]
impl TextDraw {
	
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้าง TextDraw ขึ้นมาบนหน้าจอ
    #[must_use]
    pub fn create(position: Vector2, text: &str) -> Option<TextDraw> {
        let mut _id = -1;
        functions::TextDraw_Create(position.x, position.y, text, &mut _id)
    }

    /// ลบ TextDraw ที่สร้างไว้ออกไปจากระบบ
    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::TextDraw_Destroy(self)
    }

    #[must_use]
    pub fn is_shown_for_player(&self, player: &Player) -> bool {
        functions::TextDraw_IsVisibleForPlayer(player, self)
    }

    #[must_use]
    pub fn set_letter_size(&self, size: Vector2) -> bool {
        functions::TextDraw_SetLetterSize(self, size.x, size.y)
    }

    #[must_use]
    pub fn set_text_size(&self, size: Vector2) -> bool {
        functions::TextDraw_SetTextSize(self, size.x, size.y)
    }

    #[must_use]
    pub fn set_alignment(&self, alignment: TextDrawAlignmentTypes) -> bool {
        functions::TextDraw_SetAlignment(self, alignment as i32)
    }

    #[must_use]
    pub fn set_color(&self, colour: Colour) -> bool {
        functions::TextDraw_SetColor(self, colour.rgba())
    }

    /// เปิด/ปิดการใช้งานกรอบพื้นหลัง (Box) ของ TextDraw
    #[must_use]
    pub fn use_box(&self, use_box: bool) -> bool {
        functions::TextDraw_SetUseBox(self, use_box)
    }

    #[must_use]
    pub fn set_box_color(&self, colour: Colour) -> bool {
        functions::TextDraw_SetBoxColor(self, colour.rgba())
    }

    /// กำหนดขนาดเงา (Shadow) ของข้อความบน TextDraw
    #[must_use]
    pub fn set_shadow(&self, size: i32) -> bool {
        functions::TextDraw_SetShadow(self, size)
    }

    /// กำหนดความหนาของเส้นขอบ (Outline) ของข้อความบน TextDraw
    #[must_use]
    pub fn set_outline(&self, size: i32) -> bool {
        functions::TextDraw_SetOutline(self, size)
    }

    #[must_use]
    pub fn set_background_color(&self, colour: Colour) -> bool {
        functions::TextDraw_SetBackgroundColor(self, colour.rgba())
    }

    #[must_use]
    pub fn set_style(&self, font: TextDrawStyle) -> bool {
        functions::TextDraw_SetFont(self, font as i32)
    }

    /// ปรับสัดส่วนระยะห่างของตัวอักษรให้สมดุล (Proportional)
    #[must_use]
    pub fn set_proportional(&self, set: bool) -> bool {
        functions::TextDraw_SetSetProportional(self, set)
    }

    /// กำหนดอนุญาตให้ TextDraw สามารถถูกคลิกเลือกได้หรือไม่
    #[must_use]
    pub fn set_selectable(&self, set: bool) -> bool {
        functions::TextDraw_SetSelectable(self, set)
    }

    /// แสดง TextDraw นี้ให้กับผู้เล่นเป้าหมาย
    #[must_use]
    pub fn show_for_player(&self, player: &Player) -> bool {
        functions::TextDraw_ShowForPlayer(player, self)
    }

    /// ซ่อน TextDraw นี้จากผู้เล่นเป้าหมาย
    #[must_use]
    pub fn hide_for_player(&self, player: &Player) -> bool {
        functions::TextDraw_HideForPlayer(player, self)
    }
	
    /// แสดง TextDraw นี้ให้กับผู้เล่นทุกคน
    #[must_use]
    pub fn show_for_all(&self) -> bool {
        functions::TextDraw_ShowForAll(self)
    }

    /// ซ่อน TextDraw นี้จากผู้เล่นทุกคน
    #[must_use]
    pub fn hide_for_all(&self) -> bool {
        functions::TextDraw_HideForAll(self)
    }

    /// เปลี่ยนแปลงข้อความที่แสดงบน TextDraw
    #[must_use]
    pub fn set_string(&self, text: &str) -> bool {
        functions::TextDraw_SetString(self, text)
    }

    /// กำหนดโมเดลสำหรับ TextDraw ประเภท Model Preview
    #[must_use]
    pub fn set_preview_model(&self, model: i32) -> bool {
        functions::TextDraw_SetPreviewModel(self, model)
    }

    #[must_use]
    pub fn set_preview_rotation(&self, rotation: Vector3, zoom: f32) -> bool {
        functions::TextDraw_SetPreviewRot(self, rotation.x, rotation.y, rotation.z, zoom)
    }

    #[must_use]
    pub fn set_preview_veh_colour(&self, colour1: i32, colour2: i32) -> bool {
        functions::TextDraw_SetPreviewVehCol(self, colour1, colour2)
    }

    /// กำหนดตำแหน่งแกนพิกัดของ TextDraw
    #[must_use]
    pub fn set_pos(&self, pos: Vector2) -> bool {
        functions::TextDraw_SetPos(self, pos.x, pos.y)
    }

    /// ดึงข้อความปัจจุบันของ TextDraw
    #[must_use]
    pub fn get_string(&self) -> String {
        let mut text = String::new();
        functions::TextDraw_GetString(self, &mut text, 16);
        text
    }

    /// ดึงขนาด (กว้าง x สูง) ของตัวอักษรบน TextDraw
    #[must_use]
    pub fn get_letter_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::TextDraw_GetLetterSize(self, &mut size.x, &mut size.y);
        size
    }

    /// ดึงขนาดความกว้างและความสูงตามแนวแกน X และ Y ของ TextDraw
    #[must_use]
    pub fn get_text_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::TextDraw_GetTextSize(self, &mut size.x, &mut size.y);
        size
    }
	
    /// ดึงพิกัดตำแหน่งปัจจุบันของ TextDraw
    #[must_use]
    pub fn get_pos(&self) -> Vector2 {
        let mut pos = Vector2::default();
        functions::TextDraw_GetPos(self, &mut pos.x, &mut pos.y);
        pos
    }

    /// ดึงรหัสสีปัจจุบันของข้อความบน TextDraw
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::TextDraw_GetColor(self) as u32)
    }

    /// ดึงรหัสสีปัจจุบันของกรอบพื้นหลังบน TextDraw
    #[must_use]
    pub fn get_box_color(&self) -> Colour {
        Colour::from_rgba(functions::TextDraw_GetBoxColor(self) as u32)
    }

    /// ดึงรหัสสีพื้นหลังของ TextDraw
    #[must_use]
    pub fn get_background_color(&self) -> Colour {
        Colour::from_rgba(functions::TextDraw_GetBackgroundColor(self) as u32)
    }

    /// ดึงขนาดของเงาข้อความบน TextDraw
    #[must_use]
    pub fn get_shadow(&self) -> i32 {
        functions::TextDraw_GetShadow(self)
    }

    /// ดึงความหนาของเส้นขอบข้อความบน TextDraw
    #[must_use]
    pub fn get_outline(&self) -> i32 {
        functions::TextDraw_GetOutline(self)
    }

    #[must_use]
    pub fn get_style(&self) -> i32 {
        functions::TextDraw_GetFont(self)
    }

    /// ตรวจสอบว่า TextDraw นี้มีการใช้งานกรอบพื้นหลังหรือไม่
    #[must_use]
    pub fn is_box(&self) -> bool {
        functions::TextDraw_IsBox(self)
    }

    /// ตรวจสอบว่า TextDraw นี้มีการปรับระยะห่างตัวอักษรแบบสมดุลหรือไม่
    #[must_use]
    pub fn is_proportional(&self) -> bool {
        functions::TextDraw_IsProportional(self)
    }

    /// ตรวจสอบว่า TextDraw นี้สามารถคลิกเลือกได้หรือไม่
    #[must_use]
    pub fn is_selectable(&self) -> bool {
        functions::TextDraw_IsSelectable(self)
    }

    /// ดึงค่าการจัดวางตำแหน่ง (Alignment) ของข้อความบน TextDraw
    #[must_use]
    pub fn get_alignment(&self) -> TextDrawAlignmentTypes {
        num_traits::FromPrimitive::from_i32(functions::TextDraw_GetAlignment(self))
            .unwrap_or_default()
    }

    /// ดึงเลขไอดีโมเดลที่ใช้งานอยู่ของ TextDraw แบบ 3D Preview
    #[must_use]
    pub fn get_preview_model(&self) -> i32 {
        functions::TextDraw_GetPreviewModel(self)
    }

    #[must_use]
    pub fn get_preview_rotation(&self) -> (Vector3, f32) {
        let mut rotation = Vector3::default();
        let mut zoom = 0.0;
        functions::TextDraw_GetPreviewRot(
            self,
            &mut rotation.x,
            &mut rotation.y,
            &mut rotation.z,
            &mut zoom,
        );
        (rotation, zoom)
    }

    #[must_use]
    pub fn get_preview_veh_colour(&self) -> (i32, i32) {
        let mut colour1 = 0;
        let mut colour2 = 0;
        functions::TextDraw_GetPreviewVehColor(self, &mut colour1, &mut colour2);
        (colour1, colour2)
    }

    /// เปลี่ยนแปลงข้อความของ TextDraw เฉพาะกับผู้เล่นเป้าหมาย
    #[must_use]
    pub fn set_string_for_player(&self, player: &Player, text: &str) -> bool {
        functions::TextDraw_SetStringForPlayer(self, player, text)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::TextDraw_GetID(self)
    }

    #[must_use]
    pub fn from_id(id: i32) -> Option<TextDraw> {
        functions::TextDraw_FromID(id)
    }
}

pub struct PlayerTextDraw {
    handle: *const c_void,
    pub player: Player,
}

impl PlayerTextDraw {

    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void, player: Player) -> Self {
        Self { handle, player }
    }

    #[must_use]
    pub fn is_shown(&self) -> bool {
        functions::PlayerTextDraw_IsVisible(&self.player, self)
    }

    #[must_use]
    pub fn set_letter_size(&self, size: Vector2) -> bool {
        functions::PlayerTextDraw_SetLetterSize(&self.player, self, size.x, size.y)
    }

    #[must_use]
    pub fn set_text_size(&self, size: Vector2) -> bool {
        functions::PlayerTextDraw_SetTextSize(&self.player, self, size.x, size.y)
    }

    /// กำหนดการจัดวาง (Alignment) ข้อความของ PlayerTextDraw
    #[must_use]
    pub fn alignment(&self, alignment: TextDrawAlignmentTypes) -> bool {
        functions::PlayerTextDraw_SetAlignment(&self.player, self, alignment as i32)
    }

    /// กำหนดสีข้อความของ PlayerTextDraw
    #[must_use]
    pub fn color(&self, colour: Colour) -> bool {
        functions::PlayerTextDraw_SetColor(&self.player, self, colour.rgba())
    }

    /// เปิด/ปิดการใช้งานกรอบพื้นหลังของ PlayerTextDraw
    #[must_use]
    pub fn use_box(&self, box_use: bool) -> bool {
        functions::PlayerTextDraw_UseBox(&self.player, self, box_use)
    }

    #[must_use]
    pub fn set_box_color(&self, colour: Colour) -> bool {
        functions::PlayerTextDraw_SetBoxColor(&self.player, self, colour.rgba())
    }

    /// เพิ่มเงาตรงมุมล่างขวาของข้อความใน PlayerTextDraw
    #[must_use]
    pub fn set_shadow(&self, size: i32) -> bool {
        functions::PlayerTextDraw_SetShadow(&self.player, self, size)
    }

    /// กำหนดเส้นขอบข้อความ ของ PlayerTextDraw
    #[must_use]
    pub fn set_outline(&self, size: i32) -> bool {
        functions::PlayerTextDraw_SetOutline(&self.player, self, size)
    }

    /// ปรับสีพื้นหลังของ PlayerTextDraw
    #[must_use]
    pub fn background_color(&self, colour: Colour) -> bool {
        functions::PlayerTextDraw_SetBackgroundColor(&self.player, self, colour.rgba())
    }

    #[must_use]
    pub fn set_style(&self, font: TextDrawStyle) -> bool {
        functions::PlayerTextDraw_SetFont(&self.player, self, font as i32)
    }

    /// ปรับสัดส่วนระยะห่างของตัวอักษรให้สมดุล (Proportional)
    #[must_use]
    pub fn set_proportional(&self, set: bool) -> bool {
        functions::PlayerTextDraw_SetProportional(&self.player, self, set)
    }

    /// กำหนดให้ PlayerTextDraw สามารถคลิกเลือกได้หรือไม่
    #[must_use]
    pub fn set_selectable(&self, set: bool) -> bool {
        functions::PlayerTextDraw_SetSelectable(&self.player, self, set)
    }

    /// แจ้งให้แสดง PlayerTextDraw แก่ผู้เล่นที่เป็นเจ้าของ
    #[must_use]
    pub fn show(&self) -> bool {
        functions::PlayerTextDraw_Show(&self.player, self)
    }

    /// ซ่อน PlayerTextDraw จากผู้เล่นที่เป็นเจ้าของ
    #[must_use]
    pub fn hide(&self) -> bool {
        functions::PlayerTextDraw_Hide(&self.player, self)
    }

    /// เปลี่ยนแปลงข้อความใน PlayerTextDraw
    #[must_use]
    pub fn set_string(&self, text: &str) -> bool {
        functions::PlayerTextDraw_SetString(&self.player, self, text)
    }

    /// เปลี่ยนโมเดลตัวอย่าง 3D แบบ Sprite ของ PlayerTextDraw
    #[must_use]
    pub fn set_preview_model(&self, model: i32) -> bool {
        functions::PlayerTextDraw_SetPreviewModel(&self.player, self, model)
    }

    #[must_use]
    pub fn set_preview_rotation(&self, rotation: Vector3, zoom: f32) -> bool {
        functions::PlayerTextDraw_SetPreviewRot(
            &self.player,
            self,
            rotation.x,
            rotation.y,
            rotation.z,
            zoom,
        )
    }

    #[must_use]
    pub fn set_preview_veh_colour(&self, colour1: i32, colour2: i32) -> bool {
        functions::PlayerTextDraw_SetPreviewVehCol(&self.player, self, colour1, colour2)
    }

    /// กำหนดตำแหน่งแกนพิกัดของ PlayerTextDraw
    #[must_use]
    pub fn set_pos(&self, pos: Vector2) -> bool {
        functions::PlayerTextDraw_SetPos(&self.player, self, pos.x, pos.y)
    }

    /// ดึงข้อความปัจจุบันของ PlayerTextDraw
    #[must_use]
    pub fn get_string(&self) -> String {
        let mut text = String::new();
        functions::PlayerTextDraw_GetString(&self.player, self, &mut text, 16);
        text
    }

    /// ดึงขนาด (กว้าง x สูง) ของตัวอักษรบน TextDraw
    #[must_use]
    pub fn get_letter_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::PlayerTextDraw_GetLetterSize(&self.player, self, &mut size.x, &mut size.y);
        size
    }

    /// ดึงขนาดความกว้างและสูงตามแนวแกน X และ Y ของ PlayerTextDraw
    #[must_use]
    pub fn get_text_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::PlayerTextDraw_GetTextSize(&self.player, self, &mut size.x, &mut size.y);
        size
    }

    /// ดึงพิกัดตำแหน่งปัจจุบันของ PlayerTextDraw
    #[must_use]
    pub fn get_pos(&self) -> Vector2 {
        let mut pos = Vector2::default();
        functions::PlayerTextDraw_GetPos(&self.player, self, &mut pos.x, &mut pos.y);
        pos
    }

    /// ดึงรหัสสีปัจจุบันของข้อความบน PlayerTextDraw
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::PlayerTextDraw_GetColor(&self.player, self) as u32)
    }

    /// ดึงรหัสสีปัจจุบันของกรอบพื้นหลังของ PlayerTextDraw
    #[must_use]
    pub fn get_box_color(&self) -> Colour {
        Colour::from_rgba(functions::PlayerTextDraw_GetBoxColor(&self.player, self) as u32)
    }

    /// ดึงรหัสสีพื้นหลังของ PlayerTextDraw
    #[must_use]
    pub fn get_background_colour(&self) -> Colour {
        Colour::from_rgba(functions::PlayerTextDraw_GetBackgroundColor(&self.player, self) as u32)
    }

    /// ดึงขนาดของเงาข้อความบน PlayerTextDraw
    #[must_use]
    pub fn get_shadow(&self) -> i32 {
        functions::PlayerTextDraw_GetShadow(&self.player, self)
    }

    /// ดึงความหนาของเส้นขอบข้อความบน PlayerTextDraw
    #[must_use]
    pub fn get_outline(&self) -> i32 {
        functions::PlayerTextDraw_GetOutline(&self.player, self)
    }

    #[must_use]
    pub fn get_style(&self) -> i32 {
        functions::PlayerTextDraw_GetFont(&self.player, self)
    }

    /// ตรวจสอบว่า PlayerTextDraw นี้มีการใช้งานกรอบพื้นหลังหรือไม่
    #[must_use]
    pub fn is_box(&self) -> bool {
        functions::PlayerTextDraw_IsBox(&self.player, self)
    }

    /// ตรวจสอบว่า PlayerTextDraw มีการปรับระยะห่างอักษรสมมาตรหรือไม่
    #[must_use]
    pub fn is_proportional(&self) -> bool {
        functions::PlayerTextDraw_IsProportional(&self.player, self)
    }

    /// ตรวจสอบว่า PlayerTextDraw นี้เปิดรับการเลือกหรือไม่
    #[must_use]
    pub fn is_selectable(&self) -> bool {
        functions::PlayerTextDraw_IsSelectable(&self.player, self)
    }

    /// ดึงค่าการจัดวางตำแหน่ง (Alignment) ของข้อความของ PlayerTextDraw
    #[must_use]
    pub fn get_alignment(&self) -> TextDrawAlignmentTypes {
        num_traits::FromPrimitive::from_i32(functions::PlayerTextDraw_GetAlignment(
            &self.player,
            self,
        ))
        .unwrap_or_default()
    }

    /// ดึงไอดีโมเดล 3D ที่ถูกพรีวิวของ PlayerTextDraw
    #[must_use]
    pub fn get_preview_model(&self) -> i32 {
        functions::PlayerTextDraw_GetPreviewModel(&self.player, self)
    }

    #[must_use]
    pub fn get_preview_rotation(&self) -> (Vector3, f32) {
        let mut rotation = Vector3::default();
        let mut zoom = 0.0;
        functions::PlayerTextDraw_GetPreviewRot(
            &self.player,
            self,
            &mut rotation.x,
            &mut rotation.y,
            &mut rotation.z,
            &mut zoom,
        );
        (rotation, zoom)
    }

    #[must_use]
    pub fn get_preview_veh_colour(&self) -> (i32, i32) {
        let mut colour1 = 0;
        let mut colour2 = 0;
        functions::PlayerTextDraw_GetPreviewVehColor(
            &self.player,
            self,
            &mut colour1,
            &mut colour2,
        );
        (colour1, colour2)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::PlayerTextDraw_GetID(&self.player, self)
    }

    #[must_use]
    pub fn from_id(selfid: i32, player: &Player) -> Option<PlayerTextDraw> {
        functions::PlayerTextDraw_FromID(player, selfid)
    }
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, Default, num_derive::FromPrimitive)]
pub enum TextDrawAlignmentTypes {
    #[default]
    Default,
    Left,
    Center,
    Right,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum TextDrawStyle {
    FontBeckettRegular = 0,
    FontAharoniBold,
    FontBankGothic,
    FontPricedown,
    Sprite,
    Preview,
}
