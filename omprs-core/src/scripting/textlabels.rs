pub mod functions;
use crate::{players::Player, types::colour::Colour, types::vector::Vector3, vehicles::Vehicle};
pub use functions::load_functions;
use std::ffi::c_void;

pub struct TextLabel {
    handle: *const c_void,
}

impl TextLabel {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างข้อความสามมิติลอยตัว (3D Text Label) ณ จุดพิกัดบรรยากาศ
    #[must_use]
    pub fn create(
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        virtual_world: i32,
        los: bool,
    ) -> Option<TextLabel> {
        let mut _id = 0;
        functions::TextLabel_Create(
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            virtual_world,
            los,
            &mut _id,
        )
    }

    /// ลบข้อความสามมิติทิ้ง (ที่สร้างด้วย `Create3DTextLabel`)
    #[must_use]
    pub fn delete(&self) -> bool {
        functions::TextLabel_Destroy(self)
    }

    /// เกาะติดข้อความสามมิติไปยังผู้เล่น
    #[must_use]
    pub fn attach_to_player(&self, player: &Player, offset: Vector3) -> bool {
        functions::TextLabel_AttachToPlayer(self, player, offset.x, offset.y, offset.z)
    }

    /// เกาะติดข้อความสามมิติไปยังยานพาหนะเฉพาะเจาะจง
    #[must_use]
    pub fn attach_to_vehicle(&self, vehicle: &Vehicle, offset: Vector3) -> bool {
        functions::TextLabel_AttachToVehicle(self, vehicle, offset.x, offset.y, offset.z)
    }

    /// อัปเดตข้อมูลข้อความและสีของป้าย 3D
    #[must_use]
    pub fn update_text(&self, colour: Colour, text: &str) -> bool {
        functions::TextLabel_UpdateText(self, colour.rgba(), text)
    }

    /// ตรวจสอบว่าป้ายข้อความสามมิติถูกโหลดแสดงผลในจอผู้เล่นเป้าหมายหรือยัง
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::TextLabel_IsStreamedIn(player, self)
    }

    /// ดึงข้อความจากป้ายข้อมูลสามมิติ
    #[must_use]
    pub fn get_text(&self) -> String {
        let mut output = String::new();
        functions::TextLabel_GetText(self, &mut output, 64);
        output
    }

    /// ดึงสีจากป้ายข้อมูลสามมิติ
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::TextLabel_GetColor(self))
    }

    /// ดึงพิกัดจุดที่ตัังของข้อความสามมิติ
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut out = Vector3::default();
        functions::TextLabel_GetPos(self, &mut out.x, &mut out.y, &mut out.z);
        out
    }

    /// กำหนดระยะการวาดภาพมองเห็นป้ายสัญลักษณ์สามมิติบนหน้าจอ
    #[must_use]
    pub fn set_draw_distance(&self, distance: f32) -> bool {
        functions::TextLabel_SetDrawDistance(self, distance)
    }

    /// ดึงระยะการวาดภาพมองเห็นปัจจุบัน
    #[must_use]
    pub fn get_draw_distance(&self) -> f32 {
        functions::TextLabel_GetDrawDistance(self)
    }

    /// ตรวจสอบว่าเปิดการมองทะลุกำแพง (Line-of-Sight) ไว้หรือไม่
    #[must_use]
    pub fn get_los(&self) -> bool {
        functions::TextLabel_GetLOS(self)
    }

    /// ตั้งค่ารูปแบบสายตามองทะลุกำแพงของสัญลักษณ์
    #[must_use]
    pub fn set_los(&self, status: bool) -> bool {
        functions::TextLabel_SetLOS(self, status)
    }

    /// ดึงรหัสไอดีโลกส่วนตัว (Virtual World) ที่ป้ายสังกัดอยู่
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::TextLabel_GetVirtualWorld(self)
    }

    /// ตั้งค่าให้ป้ายข้อความปรากฏในโลกส่วนตัวของ Virtual World เป้าหมาย
    #[must_use]
    pub fn set_virtual_world(&self, world: i32) -> bool {
        functions::TextLabel_SetVirtualWorld(self, world)
    }

    /// ดึงคุณสมบัติข้อมูลที่ป้ายนี้เกาะติดอยู่ (ผู้เล่น/ยานพาหนะ)
    #[must_use]
    pub fn get_attached_data(&self) -> TextLabelAttachmentData {
        let mut data = TextLabelAttachmentData::default();
        functions::TextLabel_GetAttachedData(self, &mut data.player_id, &mut data.vehicle_id);
        data
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::TextLabel_GetID(self)
    }

    #[must_use]
    pub fn from_id(id: i32) -> Option<TextLabel> {
        functions::TextLabel_FromID(id)
    }
}

#[derive(Clone, Copy)]
pub struct PlayerTextLabel {
    handle: *const c_void,
    pub player: Player,
}

impl PlayerTextLabel {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void, player: Player) -> Self {
        Self { handle, player }
    }

    /// อัปเดตข้อความและสีเฉพาะผู้เล่น
    #[must_use]
    pub fn update_text(&self, colour: Colour, text: &str) -> bool {
        functions::PlayerTextLabel_UpdateText(&self.player, self, colour.rgba(), text)
    }

    /// ดึงข้อความป้าย 3D ของผู้เล่น
    #[must_use]
    pub fn get_text(&self) -> String {
        let mut output = String::new();
        functions::PlayerTextLabel_GetText(&self.player, self, &mut output, 64);
        output
    }

    /// ดึงสีแพทเทิร์นส่วนตัวของป้ายผู้เล่น
    #[must_use]
    pub fn get_color(&self) -> Colour {
        let mut colourint = 0;
        functions::PlayerTextLabel_GetColor(&self.player, self, &mut colourint);
        Colour::from_rgba(colourint)
    }

    /// ดึงชุดพิกัดป้าย 3D ส่วนตัว
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut out = Vector3::default();
        functions::PlayerTextLabel_GetPos(&self.player, self, &mut out.x, &mut out.y, &mut out.z);
        out
    }

    #[must_use]
    pub fn set_draw_distance(&self, distance: f32) -> bool {
        functions::PlayerTextLabel_SetDrawDistance(&self.player, self, distance)
    }

    /// ดึงระยะทางสุดสายตาของป้ายข้อความส่วนตัว
    #[must_use]
    pub fn get_draw_distance(&self) -> f32 {
        functions::PlayerTextLabel_GetDrawDistance(&self.player, self)
    }

    /// ตรวจสอบการทะลุกำแพงในสายตา (LOS) เฉพาะผู้เล่น
    #[must_use]
    pub fn get_los(&self) -> bool {
        functions::PlayerTextLabel_GetLOS(&self.player, self)
    }

    #[must_use]
    pub fn set_los(&self, status: bool) -> bool {
        functions::PlayerTextLabel_SetLOS(&self.player, self, status)
    }

    /// ดึงข้อมูลออบเจกต์ต้นทางที่ข้อความนี้เกาะติดไว้
    #[must_use]
    pub fn get_attached_data(&self) -> TextLabelAttachmentData {
        let mut data = TextLabelAttachmentData::default();
        functions::PlayerTextLabel_GetAttachedData(
            &self.player,
            self,
            &mut data.player_id,
            &mut data.vehicle_id,
        );
        data
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::PlayerTextLabel_GetID(&self.player, self)
    }

    #[must_use]
    pub fn get_from_id(id: i32, player: &Player) -> Option<PlayerTextLabel> {
        functions::PlayerTextLabel_FromID(player, id)
    }
}

#[repr(C)]
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct TextLabelAttachmentData {
    pub player_id: i32,
    pub vehicle_id: i32,
}
