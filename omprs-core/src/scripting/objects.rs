pub mod events;
pub mod functions;

use crate::{
    players::Player,
    runtime::queue_api_call,
    types::{colour::Colour, vector::Vector3},
    vehicles::Vehicle,
};

pub use functions::load_functions;
use std::ffi::c_void;

pub struct Object {
    handle: *const c_void,
}

impl Object {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างออบเจกต์ (Object) ตามพิกัดและโมเดลที่กำหนดบนโลกเกม
    #[must_use]
    pub fn create(
        model_id: i32,
        position: Vector3,
        rotation: Vector3,
        draw_distance: f32,
    ) -> Option<Object> {
        let mut _id = 0;
        functions::Object_Create(
            model_id,
            position.x,
            position.y,
            position.z,
            rotation.x,
            rotation.y,
            rotation.z,
            draw_distance,
            &mut _id,
        )
    }

    /// ลบทำลายออบเจกต์ที่สร้างไว้ทิ้งไป
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(move |object| {
            functions::Object_Destroy(&object);
        }));
    }

    /// ผูกติดออบเจกต์ทาบเข้ากับยานพาหนะ
    #[must_use]
    pub fn attach_to_vehicle(&self, vehicle: &Vehicle, offset: Vector3, rotation: Vector3) -> bool {
        functions::Object_AttachToVehicle(
            self, vehicle, offset.x, offset.y, offset.z, rotation.x, rotation.y, rotation.z,
        )
    }

    /// ผูกติดออบเจกต์อันนี้เข้ากับออบเจกต์อีกอันหนึ่ง
    #[must_use]
    pub fn attach_to_object(
        &self,
        obj_attached_to: &Object,
        offset: Vector3,
        rotation: Vector3,
        sync_rotation: bool,
    ) -> bool {
        functions::Object_AttachToObject(
            self,
            obj_attached_to,
            offset.x,
            offset.y,
            offset.z,
            rotation.x,
            rotation.y,
            rotation.z,
            sync_rotation,
        )
    }

    /// ผูกติดออบเจกต์ของผู้เล่นเข้ากับตัวผู้เล่น
    #[must_use]
    pub fn attach_to_player(&self, player: &Player, offset: Vector3, rotation: Vector3) -> bool {
        functions::Object_AttachToPlayer(
            self, player, offset.x, offset.y, offset.z, rotation.x, rotation.y, rotation.z,
        )
    }

    /// กำหนดตำแหน่งพิกัดใหม่ให้ออบเจกต์
    #[must_use]
    pub fn set_pos(&self, position: Vector3) -> bool {
        functions::Object_SetPos(self, position.x, position.y, position.z)
    }

    /// ค้นหาพิกัดโลกตั้งอยู่ปัจจุบันของออบเจกต์
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Object_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// ตั้งค่ามุมหันองศาการหมุนของออบเจกต์
    #[must_use]
    pub fn set_rotation(&self, rotation: Vector3) -> bool {
        functions::Object_SetRot(self, rotation.x, rotation.y, rotation.z)
    }

    /// ดึงองศาการหมุนปัจจุบันของออบเจกต์
    #[must_use]
    pub fn get_rotation(&self) -> Vector3 {
        let mut rotation = Vector3::default();
        functions::Object_GetRot(self, &mut rotation.x, &mut rotation.y, &mut rotation.z);
        rotation
    }

    /// ดึงรหัสไอดีโมเดล 3 มิติของออบเจกต์นี้
    #[must_use]
    pub fn get_model(&self) -> i32 {
        functions::Object_GetModel(self)
    }

    /// ปิดระบบการชนของมุมกล้องผู้เล่นกับออบเจกต์นี้
    #[must_use]
    pub fn set_no_camera_collision(&self) -> bool {
        functions::Object_SetNoCameraCollision(self)
    }

    /// สั่งให้ออบเจกต์เคลื่อนที่ไปยังพิกัดเป้าหมายด้วยความเร็วที่กำหนด
    #[must_use]
    pub fn move_object(&self, data: ObjectMoveData) -> i32 {
        self.defer_api_call(Box::new(move |object| {
            functions::Object_Move(
                &object,
                data.target_pos.x,
                data.target_pos.y,
                data.target_pos.z,
                data.speed,
                data.target_rot.x,
                data.target_rot.y,
                data.target_rot.z,
            );
        }));
        if data.speed <= 0.0 {
            return 0;
        }
        let distance = (data.target_pos - self.get_pos()).length();
        let time_ms = (distance / data.speed) * 1000.0;
        time_ms as i32
    }

    /// สั่งหยุดการเคลื่อนย้ายออบเจกต์ทันที
    #[must_use]
    pub fn stop(&self) -> bool {
        functions::Object_Stop(self)
    }

    /// ตรวจสอบว่าออบเจกต์นี้กำลังอยู่ในสถานะเคลื่อนที่หรือไม่
    #[must_use]
    pub fn is_moving(&self) -> bool {
        functions::Object_IsMoving(self)
    }

    /// สลับเปลี่ยนลวดลายพื้นผิว (Texture) ของออบเจกต์นี้ด้วยพื้นผิวจากโมเดลอื่น
    #[must_use]
    pub fn set_material(
        &self,
        material_index: i32,
        model_id: i32,
        texture_library: &str,
        texture_name: &str,
        material_colour: Colour,
    ) -> bool {
        functions::Object_SetMaterial(
            self,
            material_index,
            model_id,
            texture_library,
            texture_name,
            material_colour.argb(),
        )
    }

    /// แปลงพื้นผิวของออบเจกต์ให้กลายเป็นข้อความ (Text Material)
    #[must_use]
    pub fn set_material_text(
        &self,
        text: &str,
        material_index: i32,
        material_size: ObjectMaterialSize,
        fontface: &str,
        fontsize: i32,
        bold: bool,
        font_colour: Colour,
        background_colour: Colour,
        textalignment: ObjectMaterialTextAlign,
    ) -> bool {
        functions::Object_SetMaterialText(
            self,
            text,
            material_index,
            material_size as i32,
            fontface,
            fontsize,
            bold,
            font_colour.argb(),
            background_colour.argb(),
            textalignment as i32,
        )
    }

    /// ตั้งค่ากำหนดการปิดชนกล้องเริ่มต้นสำหรับออบเจกต์ที่เพิ่งสร้างใหม่ทั้งหมด
    #[must_use]
    pub fn set_objects_default_camera_collision(disable: bool) -> bool {
        functions::Object_SetDefaultCameraCollision(disable)
    }

    /// ดึงระยะทางสายตาสูงสุดที่สามารถมองเห็นออบเจกต์นี้ได้
    #[must_use]
    pub fn get_draw_distance(&self) -> f32 {
        functions::Object_GetDrawDistance(self)
    }

    /// ดึงความเร็วของการเคลื่อนย้ายออบเจกต์
    #[must_use]
    pub fn get_move_speed(&self) -> f32 {
        functions::Object_GetMoveSpeed(self)
    }

    /// ดึงจุดหมายปลายทางพิกัดและความเร็วที่ออบเจกต์นี้กำลังเคลื่อนที่ไป
    #[must_use]
    pub fn get_move_data(&self) -> ObjectMoveData {
        let mut data = ObjectMoveData {
            speed: functions::Object_GetMoveSpeed(self),
            ..Default::default()
        };
        functions::Object_GetMovingTargetPos(
            self,
            &mut data.target_pos.x,
            &mut data.target_pos.y,
            &mut data.target_pos.z,
        );
        functions::Object_GetMovingTargetPos(
            self,
            &mut data.target_rot.x,
            &mut data.target_rot.y,
            &mut data.target_rot.z,
        );
        data
    }

    /// ดึงข้อมูลการผูกเกาะติดของออบเจกต์นี้ (ใครคือ Base)
    #[must_use]
    pub fn get_attached_data(&self) -> ObjectAttachmentData {
        let mut data = ObjectAttachmentData::default();
        let (mut pid, mut oid, mut vid): (i32, i32, i32) = (-1, -1, -1);
        functions::Object_GetAttachedData(self, &mut pid, &mut oid, &mut vid);
        if pid != 65535 {
            data.ID = pid;
            data.attachment_type = ObjectAttachmentType::Player;
        } else if oid != 65535 {
            data.ID = oid;
            data.attachment_type = ObjectAttachmentType::Object;
        } else if vid != 65535 {
            data.ID = vid;
            data.attachment_type = ObjectAttachmentType::Vehicle;
        } else {
            data.attachment_type = ObjectAttachmentType::None;
        }
        data.sync_rotation = functions::Object_GetSyncRotation(self);
        functions::Object_GetAttachedOffset(
            self,
            &mut data.offset.x,
            &mut data.offset.y,
            &mut data.offset.z,
            &mut data.rotation.x,
            &mut data.rotation.y,
            &mut data.rotation.z,
        );
        data
    }

    /// ตรวจสอบว่าช่องเปลี่ยนพื้นผิว (Material Slot) นี้ถูกใช้งานอยู่หรือไม่
    #[must_use]
    pub fn is_material_slot_used(&self, material_index: i32) -> bool {
        functions::Object_IsMaterialSlotUsed(self, material_index)
    }

    /// ดึงข้อมูลคุณสมบัติพื้นผิวทั้งหมดบนสล็อตที่ระบุ
    #[must_use]
    pub fn get_material_data(&self, material_index: i32) -> ObjectMaterialData {
        let (
            mut model_id,
            mut texture_library,
            mut texture_name,
            mut material_colour,
            mut text,
            mut material_size,
            mut font_face,
            mut font_size,
            mut bold,
            mut font_colour,
            mut background_colour,
            mut text_alignment,
        ): (
            i32,
            String,
            String,
            i32,
            String,
            i32,
            String,
            i32,
            bool,
            i32,
            i32,
            i32,
        ) = Default::default();
        functions::Object_GetMaterial(
            self,
            material_index,
            &mut model_id,
            &mut texture_library,
            16,
            &mut texture_name,
            16,
            &mut material_colour,
        );
        functions::Object_GetMaterialText(
            self,
            material_index,
            &mut text,
            16,
            &mut material_size,
            &mut font_face,
            16,
            &mut font_size,
            &mut bold,
            &mut font_colour,
            &mut background_colour,
            &mut text_alignment,
        );
        ObjectMaterialData::new(
            model_id,
            texture_library,
            texture_name,
            Colour::from_argb(material_colour as u32),
            text,
            material_size,
            font_face,
            font_size,
            bold,
            Colour::from_argb(font_colour as u32),
            Colour::from_argb(background_colour as u32),
            text_alignment,
        )
    }

    /// ตรวจสอบว่าออบเจกต์นี้ปิดการชนมุมกล้อง (No Camera Collision) ไว้หรือไม่
    #[must_use]
    pub fn is_no_camera_collision(&self) -> bool {
        functions::Object_IsObjectNoCameraCollision(self)
    }

    /// ดึงหมายเลขประจำตัวออบเจกต์
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Object_GetID(self)
    }

    /// เชื่อมต่อสวมออบเจกต์ผ่านไอดี
    #[must_use]
    pub fn from_id(id: i32) -> Option<Object> {
        functions::Object_FromID(id)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let object_id = self.get_id();
        queue_api_call(Box::new(move || {
            let object = if let Some(object) = Self::from_id(object_id) {
                object
            } else {
                log::error!("object with id={object_id} not found");
                return;
            };
            callback(object);
        }));
    }
}

pub struct PlayerObject {
    handle: *const c_void,
    pub player: Player,
}

impl PlayerObject {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void, player: Player) -> Self {
        Self { handle, player }
    }

    /// ผูกติดออบเจกต์ส่วนตัวของผู้เล่นเข้ากับยานพาหนะ
    #[must_use]
    pub fn attach_player_object_to_vehicle(
        &self,
        vehicle: &Vehicle,
        offset: Vector3,
        rotation: Vector3,
    ) -> bool {
        functions::PlayerObject_AttachToVehicle(
            &self.player,
            self,
            vehicle,
            offset.x,
            offset.y,
            offset.z,
            rotation.x,
            rotation.y,
            rotation.z,
        )
    }

    /// เกาะติดออบเจกต์ส่วนตัวนี้ไปกับผู้เล่นเป้าหมายอื่น
    #[must_use]
    pub fn attach_player_object_to_player(
        &self,
        player_attached_to: &Player,
        offset: Vector3,
        rotation: Vector3,
    ) -> bool {
        functions::PlayerObject_AttachToPlayer(
            &self.player,
            self,
            player_attached_to,
            offset.x,
            offset.y,
            offset.z,
            rotation.x,
            rotation.y,
            rotation.z,
        )
    }

    /// เชื่อมโยงออบเจกต์ส่วนตัวนี้ ไปเกาะติดกับออบเจกต์ส่วนตัวอีกชิ้นหนึ่ง
    #[must_use]
    pub fn attach_player_object_to_object(
        &self,
        attached_to: &PlayerObject,
        offset: Vector3,
        rotation: Vector3,
    ) -> bool {
        functions::PlayerObject_AttachToObject(
            &self.player,
            self,
            attached_to,
            offset.x,
            offset.y,
            offset.z,
            rotation.x,
            rotation.y,
            rotation.z,
        )
    }

    /// ย้ายตำแหน่งของ Player Object สู่พิกัดใหม่
    #[must_use]
    pub fn set_player_object_pos(&self, position: Vector3) -> bool {
        functions::PlayerObject_SetPos(&self.player, self, position.x, position.y, position.z)
    }

    /// สืบค้นตำแหน่งปัจจุบันของออบเจกต์ผู้เล่น
    #[must_use]
    pub fn get_player_object_pos(&self) -> Vector3 {
        let mut position = Vector3::default();
        functions::PlayerObject_GetPos(
            &self.player,
            self,
            &mut position.x,
            &mut position.y,
            &mut position.z,
        );
        position
    }

    /// ตั้งค่าการหมุนแกนหันหน้าของออบเจกต์ส่วนตัวนี้
    #[must_use]
    pub fn set_player_object_rotation(&self, rotation: Vector3) -> bool {
        functions::PlayerObject_SetRot(&self.player, self, rotation.x, rotation.y, rotation.z)
    }

    /// ดึงข้อมูลมุมปรับทิศทางของออบเจกต์ผู้เล่นปัจจุบัน
    #[must_use]
    pub fn get_player_object_rotation(&self) -> Vector3 {
        let mut rotation = Vector3::default();
        functions::PlayerObject_GetRot(
            &self.player,
            self,
            &mut rotation.x,
            &mut rotation.y,
            &mut rotation.z,
        );
        rotation
    }

    /// ดึงโมเดลหมายเลขออบเจกต์ของฝั่งผู้เล่น
    #[must_use]
    pub fn get_player_object_model(&self) -> i32 {
        functions::PlayerObject_GetModel(&self.player, self)
    }

    /// สลับเปิด-ปิดระบบการทะลุกล้องสำหรับออบเจกต์ส่วนตัว
    #[must_use]
    pub fn set_player_object_no_camera_collision(&self) -> bool {
        functions::PlayerObject_SetNoCameraCollision(&self.player, self)
    }

    /// เลื่อนออบเจกต์ส่วนตัวอย่างช้าๆ หรือตามสปีดสู่เป้าหมาย
    #[must_use]
    pub fn move_player_object(&self, data: ObjectMoveData) -> i32 {
        functions::PlayerObject_Move(
            &self.player,
            self,
            data.target_pos.x,
            data.target_pos.y,
            data.target_pos.z,
            data.speed,
            data.target_rot.x,
            data.target_rot.y,
            data.target_rot.z,
        )
    }

    /// หยุดการเลื่อนไหลของออบเจกต์กลางคัน
    #[must_use]
    pub fn stop_player_object(&self) -> bool {
        functions::PlayerObject_Stop(&self.player, self)
    }

    /// ตรวจสอบว่าออบเจกต์ผู้เล่นชิ้นนี้ยังคงเคลื่อนที่อยู่หรือไม่
    #[must_use]
    pub fn is_player_object_moving(&self) -> bool {
        functions::PlayerObject_IsMoving(&self.player, self)
    }

    /// เปลี่ยนแปลงพื้นผิวของออบเจกต์ส่วนตัว (`PlayerObject`) ด้วยเท็กซ์เจอร์ใหม่
    #[must_use]
    pub fn set_player_object_material(
        &self,
        material_index: i32,
        model_id: i32,
        texture_library: &str,
        texture_name: &str,
        material_colour: Colour,
    ) -> bool {
        functions::PlayerObject_SetMaterial(
            &self.player,
            self,
            material_index,
            model_id,
            texture_library,
            texture_name,
            material_colour.argb(),
        )
    }

    /// เปลี่ยนแปลงส่วนพื้นผิวออบเจกต์ฝั่งผู้เล่นให้เป็นป้ายข้อความ
    #[must_use]
    pub fn set_player_object_material_text(
        &self,
        text: &str,
        material_index: i32,
        material_size: i32,
        fontface: &str,
        fontsize: i32,
        bold: bool,
        font_colour: Colour,
        background_colour: Colour,
        textalignment: ObjectMaterialTextAlign,
    ) -> bool {
        functions::PlayerObject_SetMaterialText(
            &self.player,
            self,
            text,
            material_index,
            material_size,
            fontface,
            fontsize,
            bold,
            font_colour.argb(),
            background_colour.argb(),
            textalignment as i32,
        )
    }

    /// คืนค่าระยะสายตาตื้นลึกของการเรนเดอร์ออบเจกต์นี้
    #[must_use]
    pub fn get_player_object_draw_distance(&self) -> f32 {
        functions::PlayerObject_GetDrawDistance(&self.player, self)
    }

    /// คืนค่าความเร็วตั้งต้นที่ออบเจกต์ส่วนตัวใช้วิ่งเคลื่อนที่ช่วงนี้
    #[must_use]
    pub fn get_player_object_move_speed(&self) -> f32 {
        functions::PlayerObject_GetMoveSpeed(&self.player, self)
    }

    #[must_use]
    pub fn get_player_object_moving_data(&self) -> ObjectMoveData {
        let mut data = ObjectMoveData {
            speed: functions::PlayerObject_GetMoveSpeed(&self.player, self),
            ..Default::default()
        };
        functions::PlayerObject_GetMovingTargetPos(
            &self.player,
            self,
            &mut data.target_pos.x,
            &mut data.target_pos.y,
            &mut data.target_pos.z,
        );
        functions::PlayerObject_GetMovingTargetRot(
            &self.player,
            self,
            &mut data.target_rot.x,
            &mut data.target_rot.y,
            &mut data.target_rot.z,
        );
        data
    }

    /// เรียกดูเส้นพันธะการเกาะติดของออบเจกต์ส่วนตัวนี้
    #[must_use]
    pub fn get_player_object_attached_data(&self) -> ObjectAttachmentData {
        let mut data = ObjectAttachmentData::default();
        let (mut pid, mut oid, mut vid): (i32, i32, i32) = (-1, -1, -1);
        functions::PlayerObject_GetAttachedData(&self.player, self, &mut pid, &mut oid, &mut vid);
        if pid != 65535 {
            data.ID = pid;
            data.attachment_type = ObjectAttachmentType::Player;
        } else if oid != 65535 {
            data.ID = oid;
            data.attachment_type = ObjectAttachmentType::Object;
        } else if vid != 65535 {
            data.ID = vid;
            data.attachment_type = ObjectAttachmentType::Vehicle;
        } else {
            data.attachment_type = ObjectAttachmentType::None;
        }
        data.sync_rotation = functions::PlayerObject_GetSyncRotation(&self.player, self);
        functions::PlayerObject_GetAttachedOffset(
            &self.player,
            self,
            &mut data.offset.x,
            &mut data.offset.y,
            &mut data.offset.z,
            &mut data.rotation.x,
            &mut data.rotation.y,
            &mut data.rotation.z,
        );
        data
    }

    /// ตรวจเช็คว่าออบเจกต์ส่วนตัวนี้มีลวดลายช่องที่ถามอยู่ไหม
    #[must_use]
    pub fn is_player_object_material_slot_used(&self, material_index: i32) -> bool {
        functions::PlayerObject_IsMaterialSlotUsed(&self.player, self, material_index)
    }

    #[must_use]
    pub fn get_player_object_material_data(&self, material_index: i32) -> ObjectMaterialData {
        let (
            mut model_id,
            mut texture_library,
            mut texture_name,
            mut material_colour,
            mut text,
            mut material_size,
            mut font_face,
            mut font_size,
            mut bold,
            mut font_colour,
            mut background_colour,
            mut text_alignment,
        ): (
            i32,
            String,
            String,
            i32,
            String,
            i32,
            String,
            i32,
            bool,
            i32,
            i32,
            i32,
        ) = Default::default();
        functions::PlayerObject_GetMaterial(
            &self.player,
            self,
            material_index,
            &mut model_id,
            &mut texture_library,
            16,
            &mut texture_name,
            16,
            &mut material_colour,
        );
        functions::PlayerObject_GetMaterialText(
            &self.player,
            self,
            material_index,
            &mut text,
            16,
            &mut material_size,
            &mut font_face,
            16,
            &mut font_size,
            &mut bold,
            &mut font_colour,
            &mut background_colour,
            &mut text_alignment,
        );
        ObjectMaterialData::new(
            model_id,
            texture_library,
            texture_name,
            Colour::from_argb(material_colour as u32),
            text,
            material_size,
            font_face,
            font_size,
            bold,
            Colour::from_argb(font_colour as u32),
            Colour::from_argb(background_colour as u32),
            text_alignment,
        )
    }

    /// ตรวจสอบว่าออบเจกต์ส่วนตัวนี้ทะลุผ่านกล้องได้หรือไม่
    #[must_use]
    pub fn is_player_object_no_camera_collision(&self) -> bool {
        functions::PlayerObject_IsNoCameraCollision(&self.player, self)
    }

    /// ดึงไอดีของออบเจกต์ส่วนตัวผู้เล่น
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::PlayerObject_GetID(&self.player, self)
    }
}

/// ข้อมูลกำหนดพิกัดสำหรับออบเจกต์ที่กำลังเคลื่อนย้ายที่ (Moving)
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct ObjectMoveData {
    /// จุดหมายปลายทางพิกัด
    pub target_pos: Vector3,
    /// จุดหมายปลายทางองศาการหมุนของออบเจกต์
    pub target_rot: Vector3,
    /// สปีดความเร็วเคลื่อนที่ (ยูนิตต่อวินาที)
    pub speed: f32,
}

/// ชนิดของจุดเกาะติดของตัวออบเจกต์
#[repr(C)]
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub enum ObjectAttachmentType {
    #[default]
    None,
    Vehicle,
    Object,
    Player,
}

/// รายละเอียดข้อมูลเกี่ยวกับการผูกโยงเกาะพื้นผิว
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct ObjectAttachmentData {
    /// ชนิดเป้าหมายที่ยึดติด
    pub attachment_type: ObjectAttachmentType,
    /// ซิงค์องศาหมุนให้หันตามออบเจกต์หลัก
    pub sync_rotation: bool,
    /// รหัสอิงอ้างของสิ่งที่เราไปเกาะ (ID)
    pub ID: i32,
    /// ระยะความห่างของการเกาะยึด
    pub offset: Vector3,
    /// องศาการหันที่ล็อกตายตอนเกาะ
    pub rotation: Vector3,
}

/// กำหนดการจัดแนวกระดานข้อความของออบเจกต์
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ObjectMaterialTextAlign {
    Left,
    Center,
    Right,
}

/// ตัวเลือกแพทเทิร์นขนาดป้ายกระดานข้อความ (Resolution Canvas)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ObjectMaterialSize {
    Size32x32 = 10,
    Size64x32 = 20,
    Size64x64 = 30,
    Size128x32 = 40,
    Size128x64 = 50,
    Size128x128 = 60,
    Size256x32 = 70,
    Size256x64 = 80,
    Size256x128 = 90,
    Size256x256 = 100,
    Size512x64 = 110,
    Size512x128 = 120,
    Size512x256 = 130,
    Size512x512 = 140,
}

/// สไตล์การกำหนดวาดพื้นผิวออบเจกต์
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ObjectMaterialType {
    None,
    Default,
    Text,
}

/// กระบวยเก็บรายละเอียดพื้นผิวที่สกัดมาได้จากออบเจกต์
#[derive(PartialEq, Clone, Debug)]
pub struct ObjectMaterialData {
    pub model_id: i32,
    pub texture_library: String,
    pub texture_name: String,
    pub material_colour: Colour,
    pub text: String,
    pub material_size: i32,
    pub font_face: String,
    pub font_size: i32,
    pub bold: bool,
    pub font_colour: Colour,
    pub background_colour: Colour,
    pub text_alignment: i32,
}

impl ObjectMaterialData {
    #[must_use]
    pub fn new(
        model_id: i32,
        texture_library: String,
        texture_name: String,
        material_colour: Colour,
        text: String,
        material_size: i32,
        font_face: String,
        font_size: i32,
        bold: bool,
        font_colour: Colour,
        background_colour: Colour,
        text_alignment: i32,
    ) -> Self {
        Self {
            model_id,
            texture_library,
            texture_name,
            material_colour,
            text,
            material_size,
            font_face,
            font_size,
            bold,
            font_colour,
            background_colour,
            text_alignment,
        }
    }
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum ObjectEditResponse {
    #[default]
    Cancel,
    Final,
    Update,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectAttachmentSlotData {
    pub model: i32,
    pub bone: i32,
    pub offset: Vector3,
    pub rotation: Vector3,
    pub scale: Vector3,
    pub colour1: Colour,
    pub colour2: Colour,
}
