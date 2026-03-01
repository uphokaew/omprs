pub mod events;
pub mod functions;

use std::ffi::c_void;

pub use functions::load_functions;

use crate::{
    players::Player,
    runtime::queue_api_call,
    types::{colour::Colour, vector::Vector2},
};

/// โครงสร้างระบุขนาดและขอบเขตของพื้นที่ `GangZone`
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct GangZonePos {
    /// พิกัดทิศตะวันตก (x) และทิศใต้ (y) ของ `GangZone`
    pub min: Vector2,
    /// พิกัดทิศตะวันออก (x) และทิศเหนือ (y) ของ `GangZone`
    pub max: Vector2,
}

impl GangZonePos {
    #[must_use]
    pub fn new(min: Vector2, max: Vector2) -> Self {
        GangZonePos { min, max }
    }
}

/// โครงสร้างหลักที่ชี้ไปยังออบเจกต์ `GangZone` ในระดับจัดการของ open.mp
pub struct GangZone {
    handle: *const c_void,
}

impl GangZone {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างพื้นที่บนเรดาร์แบบมีสี (`GangZone`)
    #[must_use]
    pub fn create(pos: GangZonePos) -> Option<Self> {
        let mut _id = 0;
        functions::GangZone_Create(pos.min.x, pos.min.y, pos.max.x, pos.max.y, &mut _id)
    }

    /// ลบ `GangZone` หรือทำลายพื้นที่บนเรดาร์ทิ้ง
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(move |gangzone| {
            functions::GangZone_Destroy(&gangzone);
        }));
    }

    /// สั่งให้พื้นที่บนเรดาร์แสดงผลกับผู้เล่นที่กำหนด
    pub fn show_for_player(&self, player: &Player, colour: Colour) {
        let player_id = player.get_id();
        self.defer_api_call(Box::new(move |gangzone| {
            let player = if let Some(player) = Player::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            functions::GangZone_ShowForPlayer(&player, &gangzone, colour.rgba());
        }));
    }

    /// สั่งให้พื้นที่บนเรดาร์แสดงผลกับผู้เล่นทุกคนในแผนที่
    pub fn show_for_all(&self, colour: Colour) {
        self.defer_api_call(Box::new(move |gangzone| {
            functions::GangZone_FlashForAll(&gangzone, colour.rgba());
        }));
    }

    /// ซ่อนพื้นที่บนเรดาร์จากผู้เล่นที่กำหนด
    pub fn hide_for_player(&self, player: &Player) {
        let player_id = player.get_id();
        self.defer_api_call(Box::new(move |gangzone| {
            let player = if let Some(player) = Player::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            functions::GangZone_HideForPlayer(&player, &gangzone);
        }));
    }

    /// ซ่อนพื้นที่บนเรดาร์สำหรับทุกคน
    pub fn hide_for_all(&self) {
        self.defer_api_call(Box::new(move |gangzone| {
            functions::GangZone_HideForAll(&gangzone);
        }));
    }

    /// ทำพื้นที่บนเรดาร์ให้กะพริบสำหรับผู้เล่นที่กำหนดด้วยสีที่ต้องการ
    #[must_use]
    pub fn flash_for_player(&self, player: &Player, colour: Colour) -> bool {
        functions::GangZone_FlashForPlayer(player, self, colour.rgba())
    }

    /// ทำพื้นที่บนเรดาร์ให้กะพริบสำหรับทุกคนพร้อมกัน
    #[must_use]
    pub fn flash_for_all(&self, colour: Colour) -> bool {
        functions::GangZone_FlashForAll(self, colour.rgba())
    }

    /// หยุดการกะพริบพื้นที่เรดาร์ของผู้เล่นเป้าหมาย
    #[must_use]
    pub fn stop_flash_for_player(&self, player: &Player) -> bool {
        functions::GangZone_StopFlashForPlayer(player, self)
    }

    /// หยุดการกะพริบพื้นที่บนเรดาร์สำหรับผู้เล่นทั้งหมด
    #[must_use]
    pub fn stop_flash_for_all(&self) -> bool {
        functions::GangZone_StopFlashForAll(self)
    }

    /* /// Checks if a gangzone id is valid or not
    pub fn is_valid_id(gangzoneid: isize) -> bool {
        functions::IsValidGangZoneID(gangzoneid)
    }
    */

    /// ตรวจสอบว่าผู้เล่นเป้าหมายกำลังยืนอยู่ในพื้นที่เรดาร์หรือไม่
    #[must_use]
    pub fn is_player_in_gang_zone(&self, player: &Player) -> bool {
        functions::GangZone_IsPlayerIn(player, self)
    }

    /// ตรวจสอบการมองเห็นพื้นที่นี้บนแผนที่ของผู้เล่นเป้าหมาย
    #[must_use]
    pub fn is_visible_for_player(&self, player: &Player) -> bool {
        functions::GangZone_IsVisibleForPlayer(player, self)
    }

    /// ดึงรหัสสีของแผนที่พื้นที่เรดาร์นี้สำหรับผู้เล่น
    #[must_use]
    pub fn get_color_for_player(&self, player: &Player) -> i32 {
        functions::GangZone_GetColorForPlayer(player, self)
    }

    /// รหัสสีการกะพริบในพื้นที่เรดาร์สำหรับผู้เล่น
    #[must_use]
    pub fn get_flash_color_for_player(&self, player: &Player) -> i32 {
        functions::GangZone_GetFlashColorForPlayer(player, self)
    }

    /// ตรวจวัดสถานะว่าแผนที่กำลังกะพริบอยู่หรือไม่
    #[must_use]
    pub fn is_flashing_for_player(&self, player: &Player) -> bool {
        functions::GangZone_IsFlashingForPlayer(player, self)
    }

    /// ขอรับพิกัดสี่ตำแหน่งของพื้นที่เรดาร์
    #[must_use]
    pub fn get_pos(&self) -> GangZonePos {
        let mut pos = GangZonePos::default();
        functions::GangZone_GetPos(
            self,
            &mut pos.min.x,
            &mut pos.min.y,
            &mut pos.max.x,
            &mut pos.max.y,
        );
        pos
    }

    /// สั่งเปิดใช้ระบบแจ้งเตือน (Callback) เมื่อผู้เล่นเข้าออกโซนนี้
    #[must_use]
    pub fn use_check(&self, enable: bool) -> bool {
        functions::GangZone_UseCheck(self, enable)
    }

    /// คืนค่าตัวเลขไอดีของโซน
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::GangZone_GetID(self)
    }

    /// ดึงโครงสร้าง `GangZone` จากตัวเลขไอดี
    #[must_use]
    pub fn from_id(gangzoneid: i32) -> Option<GangZone> {
        functions::GangZone_FromID(gangzoneid)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self)>) {
        let gangzone_id = self.get_id();
        queue_api_call(Box::new(move || {
            let gangzone = if let Some(gangzone) = Self::from_id(gangzone_id) {
                gangzone
            } else {
                log::error!("gangzone with id={gangzone_id} not found");
                return;
            };
            callback(gangzone);
        }));
    }
}
