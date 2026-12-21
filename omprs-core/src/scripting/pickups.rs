use std::ffi::c_void;

pub mod events;
pub mod functions;

use crate::{players::Player, runtime::queue_api_call, types::vector::Vector3};
pub use functions::load_functions;

pub struct Pickup {
    handle: *const c_void,
}

#[deny(non_snake_case)]
impl Pickup {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างไอเท็มดรอปบนพื้น (Pickup) กลับมาเป็นออบเจกต์ ซึ่งสามารถนำไปอ้างอิงและลบตอภายหลังได้
    #[must_use]
    pub fn create(
        model: i32,
        pickup_type: i32,
        position: Vector3,
        virtual_world: i32,
    ) -> Option<Pickup> {
        let mut _id = -1;
        functions::Pickup_Create(
            model,
            pickup_type,
            position.x,
            position.y,
            position.z,
            virtual_world,
            &mut _id,
        )
    }

    /// เพิ่มไอเท็มดรอปบนพื้นแบบกึ่งถาวร (Static Pickup) ลงในเกม
    #[must_use]
    pub fn create_static(
        model: i32,
        pickup_type: i32,
        position: Vector3,
        virtual_world: i32,
    ) -> bool {
        functions::Pickup_AddStatic(
            model,
            pickup_type,
            position.x,
            position.y,
            position.z,
            virtual_world,
        )
    }

    /// ทำลายไอเท็มดรอปบนพื้นที่สร้างด้วยคำสั่ง `CreatePickup`
    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::Pickup_Destroy(self)
    }

    /// ตรวจสอบว่าไอเท็มดรอปแสดงผลในระยะสายตา (Streamed-in) ของผู้เล่นเป้าหมายหรือไม่
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::Pickup_IsStreamedIn(player, self)
    }

    /// ค้นหาพิกัดโลกของไอเท็มดรอปนี้
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Pickup_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// หาหมายเลขไอดีโมเดล 3 มิติของไอเท็มดรอป (Model ID)
    #[must_use]
    pub fn get_model(&self) -> i32 {
        functions::Pickup_GetModel(self)
    }

    /// ดูพฤติกรรมการดรอป (ประเภท Pickups) เช่น เกิดใหม่ได้ รับได้ครั้งเดียว ฯลฯ
    #[must_use]
    pub fn get_type(&self) -> i32 {
        functions::Pickup_GetType(self)
    }

    /// ดูรหัสไอดีโลกส่วนตัว (Virtual World) ที่ไอเท็มนี้แสดงอยู่
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Pickup_GetVirtualWorld(self)
    }

    /// แก้ไขตำแหน่งพิกัดของไอเท็มนี้
    pub fn set_pos(&self, pos: Vector3, update: bool) {
        self.defer_api_call(Box::new(move |pickup| {
            functions::Pickup_SetPos(&pickup, pos.x, pos.y, pos.z, update);
        }));
    }

    #[must_use]
    /// เปลี่ยนแปลงโมเดลของไอเท็มดรอป
    pub fn set_model(&self, model: i32, update: bool) -> bool {
        functions::Pickup_SetModel(self, model, update)
    }

    /// เปลี่ยนแปลงพฤติกรรมการดรอป (ประเภท)
    #[must_use]
    pub fn set_type(&self, pickup_type: i32, update: bool) -> bool {
        functions::Pickup_SetType(self, pickup_type, update)
    }

    /// เปลี่ยนพิกัดโลกส่วนตัว (Virtual World) ของไอเท็มนี้
    #[must_use]
    pub fn set_virtual_world(&self, virtualworld: i32) -> bool {
        functions::Pickup_SetVirtualWorld(self, virtualworld)
    }

    /// สั่งเสกไอเท็มให้แสดงผลเฉพาะเจาะจงกับผู้เล่นเป้าหมาย
    pub fn show_for_player(&self, player: &Player) {
        let player_id = player.get_id();
        self.defer_api_call(Box::new(move |pickup| {
            let player = if let Some(player) = Player::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            functions::Pickup_ShowForPlayer(&player, &pickup);
        }));
    }

    /// ซ่อนไอเท็มดรอปนี้จากระยะสายตาของผู้เล่น
    #[must_use]
    pub fn hide_for_player(&self, player: &Player) -> bool {
        functions::Pickup_HideForPlayer(player, self)
    }

    /// ตรวจสอบสถานะว่าไอเท็มดรอปนี้ถูกซ่อนจากผู้เล่นเป้าหมายอยู่หรือไม่
    #[must_use]
    pub fn is_hidden_for_player(&self, player: &Player) -> bool {
        functions::Pickup_IsHiddenForPlayer(player, self)
    }

    /// คืนค่าไอดี (ID) ของไอเท็มดรอป
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Pickup_GetID(self)
    }

    /// โหลดออบเจกต์ไอเท็มดรอปกลับมาเชื่อมต่อโดยใช้ไอดี
    #[must_use]
    pub fn get_from_id(pickupid: i32) -> Option<Pickup> {
        functions::Pickup_FromID(pickupid)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let pickup_id = self.get_id();
        queue_api_call(Box::new(move || {
            let pickup = if let Some(pickup) = Self::get_from_id(pickup_id) {
                pickup
            } else {
                log::error!("pickup with id={pickup_id} not found");
                return;
            };
            callback(pickup);
        }));
    }
}
