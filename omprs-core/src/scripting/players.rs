//! การอ้างอิงและจัดการข้อมูลตัวบุคคลของผู้เล่น (Player Management)
//!
//! โมดูลนี้รวบรวมฟังก์ชันทุกอย่างที่เกี่ยวข้องกับตัวผู้เล่น ตั้งแต่ข้อมูลพื้นฐาน
//! (เช่น ชื่อ, พลังชีวิต, อาวุธ), โหมดการเล่น (Spectate, Checkpoints) ไปจนถึง
//! การจัดการองค์ประกอบบนหน้าจอ (Dialogs, Textdraws)
pub mod events;
pub mod functions;

use super::{
    checkpoints::{self, PlayerCheckPointData, PlayerRaceCheckPointData, RaceCheckpointType},
    menus::Menu,
    textlabels::{self, PlayerTextLabel},
};

use crate::{
    actors::Actor,
    classes::PlayerClass,
    dialogs::{self, DialogStyle},
    models,
    objects::{self, Object, ObjectAttachmentSlotData, PlayerObject},
    runtime::queue_api_call,
    textdraws::{self, PlayerTextDraw},
    types::{
        animationdata::AnimationData,
        colour::Colour,
        staticarray::StaticArray,
        vector::{Vector2, Vector3, Vector4},
    },
    vehicles::Vehicle,
};

// ค่าคงที่ขนาด Buffer สำหรับ C-API string output functions
/// ความยาวสูงสุดของชื่อผู้เล่น (ตาม open.mp C-API)
pub const MAX_PLAYER_NAME: usize = 24;
/// ความยาวสูงสุดของ GPCI serial (hashcode ขนาด 40 hex + null)
pub const GPCI_LEN: usize = 64;
/// ความยาวสูงสุดของ IP address string ("255.255.255.255" + null)
pub const MAX_IP_LEN: usize = 16;
/// ความยาวสูงสุดของ IP:Port string ("255.255.255.255:65535" + null)
pub const MAX_IP_PORT_LEN: usize = 22;
/// ความยาวสูงสุดของ client version string
pub const MAX_VERSION_LEN: usize = 24;
/// ความยาวสูงสุดของสถิติเครือข่าย (Network Stats string)
pub const MAX_NET_STATS_LEN: usize = 400;

pub use functions::load_functions;
use std::os::raw::c_void;

/// โครงสร้างข้อมูลสำหรับอ้างอิงตัวผู้เล่นภายในเซิร์ฟเวอร์
#[derive(Clone, Copy)]
pub struct Player {
    handle: *const c_void,
}

impl std::fmt::Debug for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.handle.is_null() {
            write!(f, "Player(invalid)")
        } else {
            write!(f, "Player(id={})", functions::Player_GetID(self))
        }
    }
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl Player {
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    /// ตรวจสอบว่า handle ของผู้เล่นนี้ยังใช้งานได้ (ไม่ใช่ null pointer)
    /// ควรเรียกก่อนใช้งาน methods ต่างๆ เสมอ
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.handle.is_null()
    }

    /// ส่งข้อความแชทหาผู้เล่นคนนี้โดยเฉพาะ พร้อมกำหนดสีข้อความได้
    #[must_use]
    pub fn send_client_message(&self, colour: Colour, message: &str) -> bool {
        functions::Player_SendClientMessage(self, colour.rgba(), message)
    }

    // #[must_use]
    // /// ส่งข้อมูล RakNet Packet แบบดิบ (Byte Array) ไปยังผู้เล่นคนนี้เฉพาะเจาะจง
    // pub fn send_packet(&self, data: &[u8], channel: i32, broadcast: bool) -> bool {
    //     functions::Player_SendPacket(
    //         self,
    //         data.as_ptr() as usize,
    //         data.len() as i32,
    //         channel,
    //         broadcast,
    //     )
    // }

    // #[must_use]
    // /// ส่งข้อมูล RakNet RPC แบบดิบ (Byte Array) ไปยังผู้เล่นคนนี้เฉพาะเจาะจง
    // pub fn send_rpc(&self, id: i32, data: &[u8], channel: i32, broadcast: bool) -> bool {
    //     functions::Player_SendRPC(
    //         self,
    //         id,
    //         data.as_ptr() as usize,
    //         data.len() as i32,
    //         channel,
    //         broadcast,
    //     )
    // }

    /// ดึงชื่อบัญชีของผู้เล่น
    #[must_use]
    pub fn get_name(&self) -> String {
        let mut name = String::new();
        functions::Player_GetName(self, &mut name, MAX_PLAYER_NAME);
        name
    }

    /// เปลี่ยนตำแหน่งมุมกล้องของผู้เล่นชี้ไปยังพิกัดที่กำหนด
    #[must_use]
    pub fn set_camera_pos(&self, pos: Vector3) -> bool {
        functions::Player_SetCameraPos(self, pos.x, pos.y, pos.z)
    }

    /// ตั้่งค่าระดับความเมาของผู้เล่น (ทำให้กล้องส่ายและคุมรถยากขึ้น)
    #[must_use]
    pub fn set_drunk_level(&self, level: i32) -> bool {
        functions::Player_SetDrunkLevel(self, level)
    }

    /// กำหนดโลกภายในอาคาร (Interior) ให้กับผู้เล่น
    pub fn set_interior(&self, interior_id: i32) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetInterior(&player, interior_id);
        }));
    }

    /// ตั้งค่าระดับดาวจับกุมของตำรวจ (ดาวน้ำตาลใต้เกจเลือด)
    #[must_use]
    pub fn set_wanted_level(&self, level: i32) -> bool {
        functions::Player_SetWantedLevel(self, level)
    }

    /// เปลี่ยนสภาพอากาศที่เห็นเฉพาะผู้เล่นคนนี้
    #[must_use]
    pub fn set_weather(&self, weatherid: i32) -> bool {
        functions::Player_SetWeather(self, weatherid)
    }

    /// ดึงสภาพอากาศส่วนตัวที่ผู้เล่นคนนี้กำลังเผชิญอยู่
    #[must_use]
    pub fn get_weather(&self) -> i32 {
        functions::Player_GetWeather(self)
    }

    /// เปลี่ยนสกินตัวละคร (รหัสสกิน) ให้กับผู้เล่น
    #[must_use]
    pub fn set_skin(&self, skinid: i32) -> bool {
        functions::Player_SetSkin(self, skinid)
    }

    /// โหลดหรือปิดตัวเลือกเมนูร้านค้าภายในเกม เช่น Ammu-Nation
    #[must_use]
    pub fn set_shop_name(&self, shopname: &str) -> bool {
        functions::Player_SetShopName(self, shopname)
    }

    /// มอบหรือหักเงินในกระเป๋าผู้เล่น (ระบุค่าบวกหรือลบ)
    #[must_use]
    pub fn give_money(&self, amount: i32) -> bool {
        functions::Player_GiveMoney(self, amount)
    }

    /// ล็อกจุดรันมุมกล้องของผู้เล่นให้หันไปมองยังจุดพิกัดเป้าหมาย
    #[must_use]
    pub fn set_camera_look_at(&self, pos: Vector3, cut: PlayerCameraCutType) -> bool {
        functions::Player_SetCameraLookAt(self, pos.x, pos.y, pos.z, cut as i32)
    }

    /// คืนค่ามุมกล้องผู้เล่นให้กลับมาอยู่ด้านหลังตัวละครตามปกติ (หลังใช้ฟังก์ชันกล้อง)
    #[must_use]
    pub fn set_camera_behind_player(&self) -> bool {
        functions::Player_SetCameraBehind(self)
    }

    /// สร้างระเบิดเอฟเฟกต์ตามพิกัดที่จะมองเห็นได้แค่ผู้เล่นคนนี้คนเดียว
    #[must_use]
    pub fn create_explosion(&self, pos: Vector3, explosion_type: i32, radius: f32) -> bool {
        functions::Player_CreateExplosion(self, pos.x, pos.y, pos.z, explosion_type, radius)
    }

    /// สั่งเล่นสตรีมเสียงผ่าน URL เฉพาะผู้เล่นคนนี้
    #[must_use]
    pub fn play_audio_stream(&self, url: &str, pos: Vector3, distance: f32, use_pos: bool) -> bool {
        functions::Player_PlayAudioStream(self, url, pos.x, pos.y, pos.z, distance, use_pos)
    }

    /// สั่งหยุดสตรีมเสียงเพลงที่กำลังเล่นอยู่ของผู้เล่น
    #[must_use]
    pub fn stop_audio_stream(&self) -> bool {
        functions::Player_StopAudioStream(self)
    }

    /// สร้างข้อความประกาศการฆ่า (Killfeed) ด้านขวาบนของหน้าจอให้ผู้เล่นทุกคนเห็น
    #[must_use]
    pub fn send_death_message(
        &self,
        killer: &Player,
        killee: &Player,
        weapon: PlayerWeapon,
    ) -> bool {
        functions::Player_SendDeathMessage(self, killer, killee, weapon as i32)
    }

    /// สลับเปิดหรือปิดขอบดำมุมกล้องดุจภาพยนตร์ (Widescreen)
    #[must_use]
    pub fn toggle_widescreen(&self, enable: bool) -> bool {
        functions::Player_ToggleWidescreen(self, enable)
    }

    /// ตรวจสอบว่าโหมด Widescreen ของผู้เล่นกำลังเปิดอยู่หรือไม่
    #[must_use]
    pub fn is_widescreen_toggled(&self) -> bool {
        functions::Player_IsWidescreenToggled(self)
    }

    /// ตั้งค่าปริมาณเลือดทางกายภาพ (HP) ของผู้เล่น
    pub fn set_health(&self, health: f32) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetHealth(&player, health);
        }));
    }

    /// อ่านค่าเลือดปัจจุบันของผู้เล่น
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::Player_GetHealth(self)
    }

    /// กำหนดค่าเกราะกันกระสุนให้ผู้เล่น
    #[must_use]
    pub fn set_armour(&self, armour: f32) -> bool {
        functions::Player_SetArmor(self, armour)
    }

    /// เช็คปริมาณเกราะของผู้เล่นว่ายังเหลืออยู่เท่าไหร่
    #[must_use]
    pub fn get_armour(&self) -> f32 {
        functions::Player_GetArmor(self)
    }

    /// ย้ายสลับทีมของผู้เล่นไปยังทีมไอดีใหม่
    #[must_use]
    pub fn set_team(&self, teamid: i32) -> bool {
        functions::Player_SetTeam(self, teamid)
    }

    /// ดึงไอดีทีมประจำตัวที่ผู้เล่นคนนี้สังกัดอยู่
    #[must_use]
    pub fn get_team(&self) -> i32 {
        functions::Player_GetTeam(self)
    }

    /// ตั้งค่าคะแนน (Score/Level) ของผู้เล่นในเซิร์ฟเวอร์
    #[must_use]
    pub fn set_score(&self, score: i32) -> bool {
        functions::Player_SetScore(self, score)
    }

    /// คืนค่าตัวเลขคะแนนสะสม (Score) ในขณะนั้น
    #[must_use]
    pub fn get_score(&self) -> i32 {
        functions::Player_GetScore(self)
    }

    /// ดึงหมายเลขชุดสกินหรือคลาสที่ผู้เล่นสวมใส่อยู่
    #[must_use]
    pub fn get_skin(&self) -> i32 {
        functions::Player_GetSkin(self)
    }

    /// ตั้งค่าสีของป้ายชื่อ (Nametag) และเรดาร์ (Blip) ให้กับผู้เล่น
    #[must_use]
    pub fn set_color(&self, colour: Colour) -> bool {
        functions::Player_SetColor(self, colour.rgba())
    }

    /// ดึงสีปัจจุบันของป้ายชื่อและเรดาร์ของผู้เล่น
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::Player_GetColor(self))
    }

    /// ค้นหาสีตั้งต้นดั้งเดิมประจำไอดีของผู้เล่น
    #[must_use]
    pub fn get_default_colour(&self) -> Colour {
        Colour::from_rgba(functions::Player_GetDefaultColor(self))
    }

    /// ตรวจสอบระดับความเมา (Drunk Level) ของผู้เล่น
    #[must_use]
    pub fn get_drunk_level(&self) -> i32 {
        functions::Player_GetDrunkLevel(self)
    }

    /// มอบอาวุธและจำนวนกระสุนที่กำหนดให้กับผู้เล่น
    #[must_use]
    pub fn give_weapon(&self, data: WeaponSlotData) -> bool {
        functions::Player_GiveWeapon(self, data.id as i32, data.ammo as i32)
    }

    /// ลบดึงเอาอาวุธเป้าหมายออกจากตัวผู้เล่น
    #[must_use]
    pub fn remove_weapon(&self, weaponid: u8) -> bool {
        functions::Player_RemoveWeapon(self, i32::from(weaponid))
    }

    /// ตรวจสอบจำนวนเงินสดในตัวผู้เล่น
    #[must_use]
    pub fn get_money(&self) -> i32 {
        functions::Player_GetMoney(self)
    }

    /// รีเซ็ตลบเงินทั้งหมดในตัวผู้เล่นให้กลายเป็น 0
    #[must_use]
    pub fn reset_money(&self) -> bool {
        functions::Player_ResetMoney(self)
    }

    /// เปลี่ยนหรือตั้งชื่อในเกมให้กับผู้เล่น
    #[must_use]
    pub fn set_name(&self, name: &str) -> PlayerNameStatus {
        PlayerNameStatus::from(functions::Player_SetName(self, name))
    }

    /// ตรวจสอบสถานะการเล่นปัจจุบัน (เดิน, ขับรถ, เกิดใหม่ ฯลฯ)
    #[must_use]
    pub fn get_state(&self) -> PlayerState {
        PlayerState::from(functions::Player_GetState(self))
    }

    /// ดึงค่าความหน่วงของอินเทอร์เน็ต (Ping) ที่เชื่อมต่อกับเซิร์ฟเวอร์
    #[must_use]
    pub fn get_ping(&self) -> i32 {
        functions::Player_GetPing(self)
    }

    /// ดึงรหัสไอดีอาวุธที่ตัวผู้เล่นกำลังถือยู่ปัจจุบัน
    #[must_use]
    pub fn get_weapon(&self) -> PlayerWeapon {
        num_traits::FromPrimitive::from_i32(functions::Player_GetWeapon(self)).unwrap_or_default()
    }

    /// ตั้งค่าเวลาโลกภายในเกมบังคับเฉพาะมุมมองเจาะจงที่ผู้เล่นนี้
    #[must_use]
    pub fn set_time(&self, hour: i32, minute: i32) -> bool {
        functions::Player_SetTime(self, hour, minute)
    }

    /// ดึงค่าเวลาโลกภายในมุมมองเกมของผู้เล่นนี้
    #[must_use]
    pub fn get_time(&self) -> (i32, i32) {
        let mut hour = 0;
        let mut minute = 0;
        functions::Player_GetTime(self, &mut hour, &mut minute);
        (hour, minute)
    }

    /// เปิด-ปิดนาฬิกาแสดงเวลาภายในมุมขวาบนของเกมผู้เล่น
    #[must_use]
    pub fn toggle_clock(&self, enable: bool) -> bool {
        functions::Player_ToggleClock(self, enable)
    }

    /// ตรวจสอบว่านาฬิกามุมจอของผู้เล่นนี้กำลังเปิดอยู่หรือไม่
    #[must_use]
    pub fn has_clock_enabled(&self) -> bool {
        functions::Player_HasClock(self)
    }

    /// บังคับเตะผู้เล่นคนนี้กลับไปยังหน้าต่างเลือกคลาสตัวละคร
    pub fn force_class_selection(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_ForceClassSelection(&player);
        }));
    }

    /// อ่านจำนวนดาวจับกุม (Wanted Level) ของผู้เล่น
    #[must_use]
    pub fn get_wanted_level(&self) -> i32 {
        functions::Player_GetWantedLevel(self)
    }

    /// กำหนดรูปแบบศิลปะการต่อสู้ (Fighting Style) ให้ผู้เล่นใช้เตะต่อย
    #[must_use]
    pub fn set_fighting_style(&self, style: PlayerFightingStyle) -> bool {
        functions::Player_SetFightingStyle(self, style as i32)
    }

    /// ดึงประเภทของศิลปะการต่อสู้ที่ผู้เล่นใช้งานอยู่
    #[must_use]
    pub fn get_fighting_style(&self) -> PlayerFightingStyle {
        num_traits::FromPrimitive::from_i32(functions::Player_GetFightingStyle(self))
            .unwrap_or(PlayerFightingStyle::Normal)
    }

    /// กำหนดสปีดแรงผลักความเร็วให้ตัวผู้เล่นพุ่งไปในอวกาศแนวระนาบแกน X, Y, Z
    pub fn set_velocity(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetVelocity(&player, pos.x, pos.y, pos.z);
        }));
    }

    /// อ่านความเร็วและทิศทางการเคลื่อนที่ของตัวผู้เล่นในขณะที่มีแรงกระทำหรือการร่วงหล่น
    #[must_use]
    pub fn get_velocity(&self) -> Vector3 {
        let mut pos = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Player_GetVelocity(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// ดึงพิกัดตำแหน่งของมุมกล้องผู้เล่น
    #[must_use]
    pub fn get_camera_pos(&self) -> Vector3 {
        let mut pos = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Player_GetCameraPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// ดึงเวกเตอร์ทิศทางการหันของมุมกล้องผู้เล่น
    #[must_use]
    pub fn get_camera_front_vector(&self) -> Vector3 {
        let mut front = Vector3::default();
        functions::Player_GetCameraFrontVector(self, &mut front.x, &mut front.y, &mut front.z);
        front
    }

    /// ดึงอัตราส่วนของมุมกล้อง (Aspect Ratio)
    #[must_use]
    pub fn get_camera_aspect_ratio(&self) -> f32 {
        functions::Player_GetCameraAspectRatio(self)
    }

    /// ดึงระดับการซูมของมุมกล้อง (Zoom)
    #[must_use]
    pub fn get_camera_zoom(&self) -> f32 {
        functions::Player_GetCameraZoom(self)
    }

    /// ดึงโหมดของมุมกล้องพื้นฐาน (SA-MP Camera Mode)
    #[must_use]
    pub fn get_camera_mode(&self) -> u8 {
        functions::Player_GetCameraMode(self) as u8
    }

    /// ดึงค่าตำแหน่งเป้าเล็งในแกน Z (Z Aim)
    #[must_use]
    pub fn get_z_aim(&self) -> f32 {
        functions::Player_GetZAim(self)
    }

    /// สรุปข้อมูลการเล็งทั้งหมดของผู้เล่นออกมาในรูปแบบ Struct เดียว
    #[must_use]
    pub fn get_aim_data(&self) -> PlayerAimData {
        PlayerAimData {
            cam_front_vector: self.get_camera_front_vector(),
            cam_pos: self.get_camera_pos(),
            aim_z: self.get_z_aim(),
            cam_zoom: self.get_camera_zoom(),
            aspect_ratio: self.get_camera_aspect_ratio(),
            weapon_state: self.get_weapon_state(),
            cam_mode: self.get_camera_mode(),
        }
    }

    /// คำนวณระยะห่างระหว่างตัวผู้เล่นกับพิกัดเป้าหมาย (3 มิติ)
    #[must_use]
    pub fn get_distance_from_point(&self, pos: Vector3) -> f32 {
        functions::Player_GetDistanceFromPoint(self, pos.x, pos.y, pos.z)
    }

    /// ดึงหมายเลขโลกภายในอาคาร (Interior) ที่ผู้เล่นอยู่ ณ ปัจจุบัน
    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::Player_GetInterior(self)
    }

    /// วาร์ปผู้เล่นไปยังพิกัดเป้าหมาย (X, Y, Z)
    pub fn set_pos(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetPos(&player, pos.x, pos.y, pos.z);
        }));
    }

    /// ดึงตำแหน่งพิกัดปัจจุบัน (X, Y, Z) ของตัวผู้เล่น
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Player_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// อ่านหมายเลข Virtual World ปัจจุบันของผู้เล่น
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Player_GetVirtualWorld(self)
    }

    /// ตรวจสอบว่าบัญชีไอดีนี้เป็นผู้เล่นบอท (NPC) หรือคนจริง
    #[must_use]
    pub fn is_npc(&self) -> bool {
        functions::Player_IsNPC(self)
    }

    /// ตรวจสอบว่าผู้เล่นคนนี้โหลดบนหน้าจอผู้เล่นเป้าหมายอีกคนหรือไม่
    #[must_use]
    pub fn is_streamed_in(&self, other: &Player) -> bool {
        functions::Player_IsStreamedIn(self, other)
    }

    /// สั่งเล่นเสียงพิเศษในเกม (Game Sound) เจาะจงให้ผู้เล่นได้ยิน
    #[must_use]
    pub fn play_sound(&self, sound: usize, pos: Vector3) -> bool {
        functions::Player_PlayGameSound(self, sound as i32, pos.x, pos.y, pos.z)
    }

    /// บังคับให้ผู้เล่นเข้าสู่โหมดส่องดู (Spectate) ผู้เล่นเป้าหมายคนอื่น
    pub fn spectate_player(&self, target: &Player, mode: PlayerSpectateMode) {
        let target_id = target.get_id();
        self.defer_api_call(Box::new(move |player| {
            let target = if let Some(target) = Player::from_id(target_id) {
                target
            } else {
                log::error!("target player with id={target_id} not found");
                return;
            };
            functions::Player_SpectatePlayer(&player, &target, mode as i32);
        }));
    }

    /// ตั้งค่าให้กล้องของผู้เล่นส่องดู (Spectate) ตามติดยานพาหนะคันเป้าหมาย
    pub fn spectate_vehicle(&self, vehicle: &Vehicle, mode: PlayerSpectateMode) {
        let vehicle_id = vehicle.get_id();
        self.defer_api_call(Box::new(move |player| {
            let vehicle = if let Some(vehicle) = Vehicle::get_from_id(vehicle_id) {
                vehicle
            } else {
                log::error!("vehicle with id={vehicle_id} not found");
                return;
            };
            functions::Player_SpectateVehicle(&player, &vehicle, mode as i32);
        }));
    }

    /// กำหนด Virtual World ให้กับผู้เล่น (จะมองไม่เห็นคนที่อยู่คนละมิติ)
    #[must_use]
    pub fn set_virtual_world(&self, vw: i32) -> bool {
        functions::Player_SetVirtualWorld(self, vw)
    }

    /// สร้างเส้นขอบแพทเทิร์นจำกัดพื้นที่ขอบเขตโลกของผู้เล่น
    #[must_use]
    pub fn set_world_bounds(&self, coords: Vector4) -> bool {
        functions::Player_SetWorldBounds(self, coords.x, coords.y, coords.z, coords.w)
    }

    /// ยกเลิกข้อกำจัดเขตแดนทั้งหมดออกให้เป็นปกติ
    #[must_use]
    pub fn clear_world_bounds(&self) -> bool {
        functions::Player_ClearWorldBounds(self)
    }

    /// ค้นหาขอบเขตพิกัดจินตภาพโลกของผู้เล่นที่ถูกจำกัดไว้ (World Bounds)
    #[must_use]
    pub fn get_world_bounds(&self) -> Vector4 {
        let mut pos = Vector4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        functions::Player_GetWorldBounds(self, &mut pos.x, &mut pos.y, &mut pos.z, &mut pos.w);
        pos
    }

    /// ล้างแอนิเมชันที่กำลังเล่นอยู่ทุกอย่าง (รวมถึงการขับรถ ว่ายน้ำ บินเจ็ทแพ็ค)
    pub fn clear_animations(&self, sync_type: PlayerAnimationSyncType) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_ClearAnimations(&player, sync_type as i32);
        }));
    }

    /// ค้นหาต้นทางและทิศทางขอบข่ายกระสุนนัดล่าสุดที่ถูกยิงจากผู้เล่น
    #[must_use]
    pub fn get_last_shot_vectors(&self) -> PlayerBulletData {
        let mut data = PlayerBulletData::default();
        functions::Player_GetLastShotVectors(
            self,
            &mut data.origin.x,
            &mut data.origin.y,
            &mut data.origin.z,
            &mut data.hit_pos.x,
            &mut data.hit_pos.y,
            &mut data.hit_pos.z,
        );
        data
    }

    /// สแกนมุมกล้องและส่งออกผู้เล่นคนที่อยู่ใกล้เป้าเล็งของผู้เล่นมากที่สุด
    #[must_use]
    pub fn get_camera_target_player(&self) -> Option<Player> {
        functions::Player_GetCameraTargetPlayer(self)
    }

    /// สแกนมุมกล้องและส่งออกบอท (Actor) ที่อยู่ใกล้เป้าเล็งผู้เล่นมากที่สุด
    #[must_use]
    pub fn get_camera_target_actor(&self) -> Option<Actor> {
        functions::Player_GetCameraTargetActor(self)
    }

    /// สแกนมุมกล้องส่องเป้าที่ออบเจกต์
    #[must_use]
    pub fn get_camera_target_object(&self) -> Option<Object> {
        functions::Player_GetCameraTargetObject(self)
    }

    /// สแกนหารถที่เป็นเป้าหมายกลางจอกล้องของผู้เล่น
    #[must_use]
    pub fn get_camera_target_vehicle(&self) -> Option<Vehicle> {
        functions::Player_GetCameraTargetVehicle(self)
    }

    /// สแกนหาออบเจกต์ส่วนตัว (Player Object) ที่เป็นเป้าหมายในมุมกล้อง
    #[must_use]
    pub fn get_camera_target_player_object(&self) -> Option<PlayerObject> {
        functions::Player_GetCameraTargetPlayerObject(self)
    }

    /// จับผู้เล่นยัดเข้านั่งยานพาหนะในที่นั่งที่ต้องการ
    pub fn put_in_vehicle(&self, vehicle: &Vehicle, seat_id: i32) {
        let vehicle_id = vehicle.get_id();
        self.defer_api_call(Box::new(move |player| {
            let vehicle = if let Some(vehicle) = Vehicle::get_from_id(vehicle_id) {
                vehicle
            } else {
                log::error!("vehicle with id={vehicle_id} not found");
                return;
            };
            functions::Player_PutInVehicle(&player, &vehicle, seat_id);
        }));
    }

    /// ลบตึกหรือออบเจกต์พื้นฐานของเกม GTA ออกจากหน้าจอผู้เล่น
    #[must_use]
    pub fn remove_building(&self, model: i32, pos: Vector3, radius: f32) -> bool {
        functions::Player_RemoveBuilding(self, model, pos.x, pos.y, pos.z, radius)
    }

    /// นับจำนวนทั้งหมดของอาคารหรือไอเท็มปกติที่ถูกลบไป
    #[must_use]
    pub fn get_buildings_removed(&self) -> i32 {
        functions::Player_GetBuildingsRemoved(self)
    }

    /// บังคับดึงเตะผู้เล่นกระเด็นออกจากยานพาหนะ
    pub fn remove_from_vehicle(&self, force: bool) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_RemoveFromVehicle(&player, force);
        }));
    }

    /// ลบไอคอนหมุดออกจากแผนที่ของผู้เล่น
    #[must_use]
    pub fn remove_map_icon(&self, icon_id: i32) -> bool {
        functions::Player_RemoveMapIcon(self, icon_id)
    }

    /// สร้างไอคอนหมุดรูปต่างๆ ลงบนแผนที่ (Radar/Map) ให้ผู้เล่นเห็น
    #[must_use]
    pub fn set_map_icon(
        &self,
        icon_id: i32,
        pos: Vector3,
        icon_type: i32,
        colour: Colour,
        style: MapIconStyle,
    ) -> bool {
        functions::Player_SetMapIcon(
            self,
            icon_id,
            pos.x,
            pos.y,
            pos.z,
            icon_type,
            colour.rgba(),
            style as i32,
        )
    }

    /// ยึดล้างอาวุธทั้งหมดที่มีในตัวผู้เล่น
    #[must_use]
    pub fn reset_weapons(&self) -> bool {
        functions::Player_ResetWeapons(self)
    }

    /// กำหนดจำนวนกระสุนให้กับอาวุธที่ระบุในสล็อต
    #[must_use]
    pub fn set_ammo(&self, data: WeaponSlotData) -> bool {
        functions::Player_SetAmmo(self, data.id as u8, data.ammo)
    }

    /// เปลี่ยนการถือจับอาวุธในมือให้ตรงกับชนิดที่เลือก
    #[must_use]
    pub fn set_armed_weapon(&self, weapon: PlayerWeapon) -> bool {
        functions::Player_SetArmedWeapon(self, weapon as u8)
    }

    /// สร้างข้อความแชทเด้งลอยขึ้นมาบนหัวผู้เล่น
    #[must_use]
    pub fn set_chat_bubble(
        &self,
        text: &str,
        colour: Colour,
        drawdistance: f32,
        expiretime: i32,
    ) -> bool {
        functions::Player_SetChatBubble(self, text, colour.rgba(), drawdistance, expiretime)
    }

    /// วาร์ปตัวผู้เล่นไปจุดหมาย พร้อมหาตำแหน่งแกน Z (พื้นดินปลอดภัย) ให้อัตโนมัติ
    pub fn set_pos_find_z(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetPosFindZ(&player, pos.x, pos.y, pos.z);
        }));
    }

    /// ตั้งค่าระดับความชำนาญการยิง (Skill Weapon) ของปืนแต่ละชนิด
    #[must_use]
    pub fn set_skill_level(&self, weapon: PlayerWeaponSkill, level: i32) -> bool {
        functions::Player_SetSkillLevel(self, weapon as u8, level)
    }

    /// บังคับให้ผู้เล่นทำแอ็กชันพิเศษ เช่น สวมบทบาทหรือใช้มือถือ (Special Action)
    #[must_use]
    pub fn set_special_action(&self, action: PlayerSpecialAction) -> bool {
        functions::Player_SetSpecialAction(self, action as u32)
    }

    /// เปิด-ปิดการแสดงบัตรชื่อ หลอดเลือดและสกินบนหัวผู้เล่น (Name Tag) แบบรายบุคคล
    #[must_use]
    pub fn show_name_tag(&self, other: &Player, enable: bool) -> bool {
        functions::Player_ShowNameTagForPlayer(self, other, enable)
    }

    /// สลับล็อกหรือปลดการบังคับควบคุมตัวละครของผู้เล่น (แช่แข็ง)
    #[must_use]
    pub fn toggle_controllable(&self, enable: bool) -> bool {
        functions::Player_ToggleControllable(self, enable)
    }

    /// เปลี่ยนผ่านโหมดการรับชมเข้าสู่โหมดการส่องดู Spectator
    pub fn toggle_spectating(&self, enable: bool) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_ToggleSpectating(&player, enable);
        }));
    }

    /// ยัดเยียดแอนิเมชันท่าทางให้ร่างกายผู้เล่นขยับตาม
    #[must_use]
    pub fn apply_animation(
        &self,
        animation_data: AnimationData,
        sync: PlayerAnimationSyncType,
    ) -> bool {
        functions::Player_ApplyAnimation(
            self,
            &animation_data.get_animation_library(),
            &animation_data.get_name(),
            animation_data.delta,
            animation_data.looping,
            animation_data.lock_x,
            animation_data.lock_y,
            animation_data.freeze,
            animation_data.time as u32,
            sync as i32,
        )
    }

    /// เข้าสู่โหมดแก้ไขออบเจกต์ส่วนตัวที่สวมติดอยู่บนตัว (Attachment Edit)
    #[must_use]
    pub fn edit_attached_object(&self, index: i32) -> bool {
        functions::Player_EditAttachedObject(self, index)
    }

    /// เปิดการทำงานฟังก์ชันตรวจสอบเป้าหมายกลางมุมกล้องของผู้เล่น
    #[must_use]
    pub fn enable_camera_target(&self, enable: bool) -> bool {
        functions::Player_EnableCameraTarget(self, enable)
    }

    /// เปิด-ปิดกลไกโบนัสจากการตีลังการถ (Stunt Bonus) ของเกมดั้งเดิม
    #[must_use]
    pub fn enable_stunt_bonus(&self, enable: bool) -> bool {
        functions::Player_EnableStuntBonus(self, enable)
    }

    /// ดึงจำนวนกระสุนทั้งหมดของอาวุธปัจจุบันที่เป้าหมายถืออยู่
    #[must_use]
    pub fn get_ammo(&self) -> i32 {
        functions::Player_GetPlayerAmmo(self)
    }

    /// อ่านค่า Index อ้างอิงของไฟล์แอนิเมชันที่กำลังเล่นอยู่
    #[must_use]
    pub fn get_animation_index(&self) -> i32 {
        functions::Player_GetAnimationIndex(self)
    }

    /// ดึงชื่อไลบรารีและชื่อของแอนิเมชันที่กำลังเล่นอยู่
    #[must_use]
    pub fn get_animation_name(&self) -> Option<(String, String)> {
        let index = self.get_animation_index();
        let mut lib = String::new();
        let mut name = String::new();
        if functions::Player_GetAnimationName(index, &mut lib, 64, &mut name, 64) {
            Some((lib, name))
        } else {
            None
        }
    }

    /// คืนค่ามุมหมุนทิศการหันหน้าของตัวละคร (Facing Angle)
    #[must_use]
    pub fn get_facing_angle(&self) -> f32 {
        functions::Player_GetFacingAngle(self)
    }

    /// สกัดหมายเลขไอพีแอดเดรส (IP) ของผู้เล่นที่เชื่อมต่ออยู่
    #[must_use]
    pub fn get_ip(&self) -> String {
        let mut ip = String::new();
        functions::Player_GetIp(self, &mut ip, MAX_IP_LEN);
        ip
    }

    /// อ่านแอ็กชันพิเศษตัวปัจจุบันที่ผู้เล่นกำลังทำ (Special Action)
    #[must_use]
    pub fn get_special_action(&self) -> PlayerSpecialAction {
        num_traits::FromPrimitive::from_i32(functions::Player_GetSpecialAction(self))
            .unwrap_or(PlayerSpecialAction::None)
    }

    /// ดึงรหัสหมายเลขยานพาหนะที่ผู้เล่นกำลังนั่งอยู่
    #[must_use]
    pub fn get_vehicle_id(&self) -> i32 {
        functions::Player_GetVehicleID(self)
    }

    /// ดูเบาะที่นั่งของผู้เล่นที่กำลังประจำการในยานพาหนะ
    #[must_use]
    pub fn get_vehicle_seat(&self) -> i32 {
        functions::Player_GetVehicleSeat(self)
    }

    /// อ่านประเภทและกระสุนของอาวุธที่ซ่อนอยู่ในสล็อตกระเป๋าเป้าหมาย
    #[must_use]
    pub fn get_weapon_data(&self, slot: i32) -> WeaponSlotData {
        let mut ammo: i32 = 0;
        let mut id: i32 = 0;
        functions::Player_GetWeaponData(self, slot, &mut id, &mut ammo);
        WeaponSlotData {
            ammo: ammo as _,
            id: num_traits::FromPrimitive::from_i32(id).unwrap_or_default(),
        }
    }

    /// วิเคราะห์สถานะการณ์ปัจจุบันของปืนที่ถือ (กำลังยิง, ว่าง, เติมกระสุนอยู่)
    #[must_use]
    pub fn get_weapon_state(&self) -> PlayerWeaponState {
        num_traits::FromPrimitive::from_i32(functions::Player_GetWeaponState(self))
            .unwrap_or(PlayerWeaponState::Unknown)
    }

    /// เลื่อนและวาร์ปมุมกล้องจากจุดเริ่มสู่เป้าหมายด้วยระยะเวลาลื่นไหล (Interpolate)
    #[must_use]
    pub fn interpolate_camera_pos(
        &self,
        from: Vector3,
        to: Vector3,
        time: i32,
        cut: PlayerCameraCutType,
    ) -> bool {
        functions::Player_InterpolateCameraPos(
            self, from.x, from.y, from.z, to.x, to.y, to.z, time, cut as i32,
        )
    }

    /// ปรับจุดมองของมุมกล้องเลื่อนโฉบไปจากเดิมสู่อันใหม่ (`LookAt` Interpolate)
    #[must_use]
    pub fn interpolate_camera_look_at(
        &self,
        from: Vector3,
        to: Vector3,
        time: i32,
        cut: PlayerCameraCutType,
    ) -> bool {
        functions::Player_InterpolateCameraLookAt(
            self, from.x, from.y, from.z, to.x, to.y, to.z, time, cut as i32,
        )
    }

    /// เช็คว่าสล็อตสวมใส่ออบเจกต์แต่งกายนี้ ว่างหรือถูกนำมาสวมทับแล้ว
    #[must_use]
    pub fn is_attached_object_slot_used(&self, index: i32) -> bool {
        functions::Player_IsPlayerAttachedObjectSlotUsed(self, index)
    }

    /// ยึดติดมุมกล้องของผู้เล่นไว้กับขอบออบเจกต์ (Object) ตามฉาก
    #[must_use]
    pub fn attach_camera_to_object(&self, object: &Object) -> bool {
        functions::Player_AttachCameraToObject(self, object)
    }

    /// ยึดมุมกล้องเข้ากับออบเจกต์ส่วนตัวของผู้เล่นเอง (Player Object)
    #[must_use]
    pub fn attach_camera_to_player_object(&self, object: &PlayerObject) -> bool {
        functions::Player_AttachCameraToPlayerObject(self, object)
    }

    /// ค้นหาตรวจสอบกลุ่มปุ่มคีย์บอร์ดที่ผู้เล่นกำลังกดอยู่ (เดินหน้า, กดยิง)
    #[must_use]
    pub fn get_keys(&self) -> PlayerKeyData {
        let mut keys = 0;
        let mut updown = 0;
        let mut leftright = 0;
        functions::Player_GetKeys(self, &mut keys, &mut updown, &mut leftright);
        PlayerKeyData {
            keys: keys as _,
            left_right: leftright as _,
            up_down: updown as _,
        }
    }

    #[must_use]
    pub fn get_surfing_object(&self) -> Option<Object> {
        functions::Player_GetSurfingObject(self)
    }

    #[must_use]
    pub fn get_surfing_vehicle(&self) -> Option<Vehicle> {
        functions::Player_GetSurfingVehicle(self)
    }

    #[must_use]
    pub fn get_surfing_player_object(&self) -> Option<PlayerObject> {
        functions::Player_GetSurfingPlayerObject(self)
    }

    /// ดึงค่าพิกัดออฟเซ็ตของการเกาะยานพาหนะหรือออบเจกต์ (Surfing Offsets)
    #[must_use]
    pub fn get_surfing_offsets(&self) -> Vector3 {
        let mut offsets = Vector3::default();
        functions::Player_GetSurfingOffsets(self, &mut offsets.x, &mut offsets.y, &mut offsets.z);
        offsets
    }

    /// ดึงค่าการหมุนของตัวละครในรูปแบบ Quaternions (X, Y, Z, W)
    #[must_use]
    pub fn get_rotation_quat(&self) -> (f32, f32, f32, f32) {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        let mut w = 0.0;
        functions::Player_GetRotationQuat(self, &mut x, &mut y, &mut z, &mut w);
        (x, y, z, w)
    }

    /// ดูว่าผู้เล่นคนนี้กำลังเล็งปืน (crosshair) ส่องเป้าหมายเพลเยอร์ใดอยู่
    /// หมายเหตุ: ต่างจาก `get_camera_target_player` ที่ส่องเป้าตามมุมกล้อง
    #[must_use]
    pub fn get_target_player(&self) -> Option<Player> {
        functions::Player_GetTargetPlayer(self)
    }

    /// ตรวจจับบอท (Actor) ที่มุมกล้องวางเล็งเป้าอยู่ (เหมือน `get_camera_target_actor`)
    /// หมายเหตุ: open.mp C-API ไม่มี crosshair-actor target function แยกต่างจาก camera target
    #[must_use]
    pub fn get_target_actor(&self) -> Option<Actor> {
        functions::Player_GetCameraTargetActor(self)
    }

    /// ตรวจว่าผู้เล่นกำลังนั่งอยู่ภายในยานพาหนะระบุไว้คันนี้ใช่หรือไม่
    #[must_use]
    pub fn is_in_vehicle(&self, target_vehicle: &Vehicle) -> bool {
        functions::Player_IsInVehicle(self, target_vehicle)
    }

    /// เช็คว่าเพลเยอร์กำลังอยู่ในยานพาหนะคันใดก็ตามอยู่หรือไม่
    #[must_use]
    pub fn is_in_any_vehicle(&self) -> bool {
        functions::Player_IsInAnyVehicle(self)
    }

    /// เช็คระยะทำการเปรียบเทียบว่าผู้เล่นอยู่ในรัสมีพิกัดดังกล่าวหรือไม่
    #[must_use]
    pub fn is_in_range_of_point(&self, range: f32, coord: Vector3) -> bool {
        functions::Player_IsInRangeOfPoint(self, range, coord.x, coord.y, coord.z)
    }

    /// สร้างรายงานเสียงวิทยุเรียกตำรวจคล้ายในภาคดั้งเดิมเมื่อก่อนอาชญากรรมรุนแรง
    #[must_use]
    pub fn play_crime_report(&self, suspect: &Player, crime: i32) -> bool {
        functions::Player_PlayCrimeReport(self, suspect, crime)
    }

    /// ปลดออบเจกต์เครื่องประดับตกแต่งตามชิ้นส่วนร่ายกายออก
    #[must_use]
    pub fn remove_attached_object(&self, index: i32) -> bool {
        functions::Player_RemoveAttachedObject(self, index)
    }

    /// หันองศาหน้าของตัวละครชี้ไปยังจุดใหม่ตามที่เขียนไว้
    #[must_use]
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::Player_SetFacingAngle(self, angle)
    }

    /// บังคับปรับปรุงเปลี่ยนสีชื่อผู้เล่นคนนี้ เฉพาะในจอใครบางคน (Marker For Player)
    #[must_use]
    pub fn set_marker_for_player(&self, other: &Player, colour: Colour) -> bool {
        functions::Player_SetMarkerForPlayer(self, other, colour.rgba())
    }

    /// ดึงรหัสสีปัจจุบันบนหน้าจอของคนที่เราเคยตั้งมาร์กเกอร์สีให้ (คืนค่าเป็น `Colour`)
    #[must_use]
    pub fn get_marker_for_player(&self, other: &Player) -> Colour {
        Colour::from_rgba(functions::Player_GetMarkerForPlayer(self, other))
    }

    /// อนุญาตให้ผู้เล่นคลิกขวาที่แผนที่เพื่อนวาร์ปจุดหมายได้หรือไม่
    #[must_use]
    pub fn allow_teleport(&self, allow: bool) -> bool {
        functions::Player_AllowTeleport(self, allow)
    }

    /// ตรวจสอบสิทธิ์ว่าผู้เล่นสามารถคลิกขวาวาร์ปแผนที่ได้หรือไม่
    #[must_use]
    pub fn is_teleport_allowed(&self) -> bool {
        functions::Player_IsTeleportAllowed(self)
    }

    #[must_use]
    pub fn set_remote_vehicle_collisions(&self, collide: bool) -> bool {
        functions::Player_DisableRemoteVehicleCollisions(self, !collide)
    }
    /// แสดงลูกศรเมาส์ขึ้นมากลางจอเพื่อให้ผู้เล่นกดคลิกเลือก Textdraw
    #[must_use]
    pub fn select_text_draw(&self, hover_colour: Colour) -> bool {
        functions::Player_SelectTextDraw(self, hover_colour.rgba())
    }

    /// ยกเลิกปิดการเลือก Textdraw และซ่อนเมาส์กลับไปตามเดิม
    #[must_use]
    pub fn cancel_select_text_draw(&self) -> bool {
        functions::Player_CancelSelectTextDraw(self)
    }

    /// สั่งตรวจสอบความสมบูรณ์ของหน่วยความจำฝั่งตัวเกมของผู้เล่น (Anti-Cheat)
    #[must_use]
    pub fn send_client_check(
        &self,
        action_type: i32,
        address: i32,
        offset: i32,
        count: i32,
    ) -> bool {
        functions::Player_SendClientCheck(self, action_type, address, offset, count)
    }

    /// สั่งเทเลพอร์ตผู้เล่นไปเกิดใหม่ (Spawn) ตามหน้าต่างคลาส
    pub fn spawn(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_Spawn(&player);
        }));
    }

    /// ค้นหาหมายเลขชีเรียลเครื่องคอมพิวเตอร์ (GPCI) ของผู้เล่น (แบบดัดแปลง)
    #[must_use]
    pub fn gpci(&self) -> String {
        let mut output = String::new();
        functions::Player_GPCI(self, &mut output, GPCI_LEN);
        output
    }

    /// ตรวจสอบว่าผู้เล่นคนนี้ล็อกอินด้วยรหัส RCON Admin แล้วหรือยัง
    #[must_use]
    pub fn is_admin(&self) -> bool {
        functions::Player_IsAdmin(self)
    }

    /// แจกใบแดงเตะผู้เล่นคนนี้ออกจากเซิร์ฟเวอร์ (ต้องเข้าเกมใหม่)
    pub fn kick(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_Kick(&player);
        }));
    }

    /// แสดงข้อความตัวใหญ่อยู่กลางสไตล์เกมออริจินัล (Game Text) เด้งขึ้นหน้าจอ
    #[must_use]
    pub fn show_game_text(&self, msg: &str, time: i32, style: i32) -> bool {
        functions::Player_ShowGameText(self, msg, time, style)
    }

    /// ลบข้อความ Game Text ที่กำลังแสดงอยู่ออกไปจากหน้าจอ
    #[must_use]
    pub fn hide_game_text(&self, style: i32) -> bool {
        functions::Player_HideGameText(self, style)
    }

    /// ตรวจสอบว่ามี Game Text สไตล์นี้แช่ปรากฏอยู่บนจอผู้เล่นหรือไม่
    #[must_use]
    pub fn has_game_text(&self, style: i32) -> bool {
        functions::Player_HasGameText(self, style)
    }

    #[must_use]
    /// ประติดประต่ออ่านข้อความตัวพิมพ์สไตล์ Game Text ที่ผู้เล่นได้รับ
    pub fn get_game_text(
        &self,
        style: i32,
        message: &mut String,
        time: &mut i32,
        remaining: &mut i32,
    ) -> bool {
        functions::Player_GetGameText(self, style, message, 32, time, remaining)
    }

    /// ลงดาบตราหน้าแบน (Ban) ผู้เล่นคนนี้ไม่ให้เข้าเซิร์ฟเวอร์ได้อีก
    pub fn ban(&self) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_Ban(&player);
        }));
    }

    /// พิพากษาแบนผู้เล่นพร้อมแปะป้ายเหตุผลประกอบการแบนเพิ่มเติม
    pub fn ban_ex(&self, msg: &str) {
        let msg = msg.to_owned();
        self.defer_api_call(Box::new(move |player| {
            functions::Player_BanEx(&player, &msg);
        }));
    }

    /// สร้างข้อความปลอมแปลงชื่อเลียนแบบผู้เล่นส่งไปหาผู้เล่นอีกคน
    #[must_use]
    pub fn send_message_to_player(&self, sender: &Player, message: &str) -> bool {
        functions::Player_SendMessageToPlayer(self, sender, message)
    }

    /// เช็คเวอร์ชันเกมภาคเสริม (SA-MP Client) ที่ผู้เล่นกำลังใช้งานอยู่
    #[must_use]
    pub fn get_version(&self) -> String {
        let mut output = String::new();
        functions::Player_GetVersion(self, &mut output, MAX_VERSION_LEN);
        output
    }

    /// ดึงพอยต์ระดับความชำนาญการใช้งานอาวุธต่างๆ (Skill Level)
    #[must_use]
    pub fn get_skill_level(&self, skill: i32) -> i32 {
        functions::Player_GetSkillLevel(self, skill)
    }

    /// ดึงสถานะหมายเลขของสิ่งที่ผู้เล่นกำลังส่องดู (Spectate) อยู่
    #[must_use]
    pub fn get_spectate_id(&self) -> i32 {
        functions::Player_GetPlayerSpectateID(self)
    }

    #[must_use]
    pub fn get_spectate_data(&self) -> PlayerSpectateData {
        let mut spectate_data = PlayerSpectateData {
            spectating: false,
            spectate_id: self.get_spectate_id(),
            spectate_type: num_traits::FromPrimitive::from_i32(functions::Player_GetSpectateType(
                self,
            ))
            .unwrap_or(SpectateType::None),
        };
        spectate_data.spectating = spectate_data.spectate_id != 0xFFFF;
        spectate_data
    }

    /// สกัดหมายเลข IP Address จริงๆ ในเครือข่ายของผู้เล่น (รูปแบบตัวเลข)
    #[must_use]
    pub fn get_raw_ip(&self) -> u32 {
        functions::Player_GetRawIp(self)
    }

    /// ปรับระดับแรงโน้มถ่วง (Gravity) พิเศษให้ตัวผู้เล่น (คนเดียว)
    pub fn set_gravity(&self, gravity: f32) {
        self.defer_api_call(Box::new(move |player| {
            functions::Player_SetGravity(&player, gravity);
        }));
    }

    #[must_use]
    /// คืนค่าตัวเลขแรงดึงดูดส่วนตัวที่ถูกกำหนดให้ผู้เล่นนี้
    pub fn get_gravity(&self) -> f32 {
        functions::Player_GetGravity(self)
    }

    /// แต่งตั้งผู้เล่นคนนี้เลื่อนขั้นเป็น RCON Admin
    #[must_use]
    pub fn set_admin(&self, set: bool) -> bool {
        functions::Player_SetAdmin(self, set)
    }

    /// เช็คว่าตัวละครของผู้เล่นคนนี้กระโดดลงมาเกิดใหม่ในโลกแล้วหรือยัง
    #[must_use]
    pub fn is_spawned(&self) -> bool {
        functions::Player_IsSpawned(self)
    }

    /// เช็คว่าตัวละครนี้สามารถบังคับควบคุมเดินไปมาได้หรือไม่
    #[must_use]
    pub fn is_controllable(&self) -> bool {
        functions::Player_IsControllable(self)
    }

    /// ตรวจดูว่ามุมกล้องล็อกเป้าทำงานอยู่หรือไม่
    #[must_use]
    pub fn is_camera_target_enabled(&self) -> bool {
        functions::Player_IsCameraTargetEnabled(self)
    }

    /// เสกผู้เล่นให้กลายเป็นผี (Ghost Mode) ทุลุผ่านจับต้องสิ่งอื่นไม่ได้
    #[must_use]
    pub fn toggle_ghost_mode(&self, toggle: bool) -> bool {
        functions::Player_ToggleGhostMode(self, toggle)
    }

    /// เช็คว่าโหมดผู้เล่นทะลุสิ่งกีดขวาง (Ghost Mode) กำลังทำงานอยู่หรือไม่
    #[must_use]
    pub fn get_ghost_mode(&self) -> bool {
        functions::Player_GetGhostMode(self)
    }

    /// เปิดหรืออนุญาตให้ผู้เล่นยิงอาวุธปืนได้
    #[must_use]
    pub fn allow_weapons(&self, allow: bool) -> bool {
        functions::Player_AllowWeapons(self, allow)
    }

    /// เช็คว่าผู้เล่นมีสิทธิ์ถือหรือลั่นไกอาวุธปืนตอนนี้ได้หรือไม่
    #[must_use]
    pub fn are_weapons_allowed(&self) -> bool {
        functions::Player_AreWeaponsAllowed(self)
    }

    /// ระบุว่าผู้เล่นเชื่อมต่อมาจากตัวเปิดเกมตัวดั้งเดิมของ SA-MP หรือตระกูลดัดแปลง
    #[must_use]
    pub fn is_using_official_client(&self) -> bool {
        functions::Player_IsPlayerUsingOfficialClient(self)
    }

    #[must_use]
    pub fn get_animation_data(&self) -> PlayerAnimationData {
        PlayerAnimationData {
            id: functions::Player_GetAnimationIndex(self) as u16,
            flags: functions::Player_GetAnimationFlags(self) as u16,
        }
    }

    /// ตรวจว่าเพลเยอร์ยื่นแขนออกมาจากหน้าต่างรถสาดกระสุนยิงอยู่หรือไม่
    #[must_use]
    pub fn is_in_drive_by_mode(&self) -> bool {
        functions::Player_IsInDriveByMode(self)
    }

    /// เช็คว่าผู้เล่นโดนใส่กุญแจมือไพล่หลังเอาไว้หรือเปล่า
    #[must_use]
    pub fn is_cuffed(&self) -> bool {
        functions::Player_IsCuffed(self)
    }

    /// อ่านคลาสสกินตัวละครแบบกำหนดเอง (Custom Skin) ที่ดาวน์โหลดมา
    #[must_use]
    pub fn get_custom_skin(&self) -> i32 {
        functions::Player_GetCustomSkin(self)
    }

    /// เบี่ยงเส้นทางการดาวน์โหลดโมเดลไฟล์ไปยังลิงก์เว็บโหลดเร็ว URL แทน
    #[must_use]
    pub fn redirect_download(&self, url: &str) -> bool {
        models::functions::CustomModel_RedirectDownload(self, url)
    }

    /// สร้างจุดเช็คพอยท์ (พายุไฟวงกลมสีแดง) บนพื้นถนนให้ผู้เล่นเดินไปเหยียบ
    #[must_use]
    pub fn set_player_checkpoint(&self, centre_position: Vector3, radius: f32) -> bool {
        checkpoints::functions::Checkpoint_Set(
            self,
            centre_position.x,
            centre_position.y,
            centre_position.z,
            radius,
        )
    }

    /// ปิดซ่อนเช็คพอยท์เดิมที่เคยมาร์กให้ผู้เล่นเห็นก่อนหน้านี้
    #[must_use]
    pub fn disable_player_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_Disable(self)
    }

    /// เช็คดูเงื่อนไขว่าเพลเยอร์ยืนอยู่ในวงกลมเช็คพอยท์แล้วหรือยัง
    #[must_use]
    pub fn is_player_in_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_IsPlayerIn(self)
    }

    /// เสกจุดวงกลมเช็คพอยต์สำหรับการนำทางแข่งขันรถ (Race Checkpoint)
    #[must_use]
    pub fn set_player_race_checkpoint(
        &self,
        race_check_point_type: RaceCheckpointType,
        centre_position: Vector3,
        next_position: Vector3,
        radius: f32,
    ) -> bool {
        checkpoints::functions::RaceCheckpoint_Set(
            self,
            race_check_point_type as i32,
            centre_position.x,
            centre_position.y,
            centre_position.z,
            next_position.x,
            next_position.y,
            next_position.z,
            radius,
        )
    }

    /// ยกเลิกซ่อนจุดนำทางแข่งรถ (Race Checkpoint) วงปัจจุบันออก
    #[must_use]
    pub fn disable_player_race_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_Disable(self)
    }

    /// เช็คสถานะว่าผู้เล่นได้ขับรถชนเข้าเส้นชัยของจุดนำทางปัจจุบันแล้วหรือยัง
    #[must_use]
    pub fn is_player_in_race_checkpoint(&self) -> bool {
        checkpoints::functions::Checkpoint_IsPlayerIn(self)
    }

    /// ตรวจว่าพิกัดเช็คพอยท์ปกติปรากฏมองเห็นอยู่ ณ ตอนนี้ไหม
    #[must_use]
    pub fn is_player_checkpoint_active(&self) -> bool {
        checkpoints::functions::Checkpoint_IsActive(self)
    }

    /// ศึกษาแกะรอยพิกัดที่ตั้งของเช็คพอยท์วงสีแดงในพื่นที่
    #[must_use]
    pub fn get_player_checkpoint(&self) -> PlayerCheckPointData {
        let mut center_pos = Vector3::default();
        let mut radius = 0.0;
        checkpoints::functions::Checkpoint_Get(
            self,
            &mut center_pos.x,
            &mut center_pos.y,
            &mut center_pos.z,
            &mut radius,
        );
        PlayerCheckPointData::new(center_pos, radius)
    }

    /// เช็คว่าผู้เล่นกำลังมีจุดเช็คพอยท์แข่งรถ (Race Checkpoint) เล็งนำทางให้บนจอตัวเองหรือไม่
    #[must_use]
    pub fn is_player_race_checkpoint_active(&self) -> bool {
        checkpoints::functions::RaceCheckpoint_IsActive(self)
    }

    /// ประติดประต่อแกะรอยตำแหน่งของ Race Checkpoint ในเส้นทางจุดปัจจุบัน
    #[must_use]
    pub fn get_player_race_checkpoint(&self) -> PlayerRaceCheckPointData {
        let mut center_pos = Vector3::default();
        let mut next_pos = Vector3::default();
        let mut radius = 0.0;
        checkpoints::functions::RaceCheckpoint_Get(
            self,
            &mut center_pos.x,
            &mut center_pos.y,
            &mut center_pos.z,
            &mut next_pos.x,
            &mut next_pos.y,
            &mut next_pos.z,
            &mut radius,
        );
        PlayerRaceCheckPointData::new(center_pos, next_pos, radius)
    }

    /// บังคับเปลี่ยนชุดข้อมูลการเกิดใหม่ (Spawn Info) รอการจุติรอบหน้าผู้เล่น
    #[must_use]
    pub fn set_spawn_info(&self, player_class: PlayerClass) -> bool {
        functions::Player_SetSpawnInfo(
            self,
            player_class.team,
            player_class.skin,
            player_class.spawn.x,
            player_class.spawn.y,
            player_class.spawn.z,
            player_class.angle,
            player_class.weapons[0].id as u8,
            player_class.weapons[0].ammo,
            player_class.weapons[1].id as u8,
            player_class.weapons[1].ammo,
            player_class.weapons[2].id as u8,
            player_class.weapons[2].ammo,
        )
    }

    /// ดึงรายละเอียดจุดที่ตัวละครจะไปเกิดใหม่ (Spawn) เมื่อพึ่งเข้าหน้าเลือกคลาส
    #[must_use]
    pub fn get_spawn_info(&self) -> PlayerClass {
        let mut player_class = PlayerClass::default();
        let (mut weapon1, mut ammo1, mut weapon2, mut ammo2, mut weapon3, mut ammo3): (
            u8,
            u32,
            u8,
            u32,
            u8,
            u32,
        ) = (0, 0, 0, 0, 0, 0);
        functions::Player_GetSpawnInfo(
            self,
            &mut player_class.team,
            &mut player_class.skin,
            &mut player_class.spawn.x,
            &mut player_class.spawn.y,
            &mut player_class.spawn.z,
            &mut player_class.angle,
            &mut weapon1,
            &mut ammo1,
            &mut weapon2,
            &mut ammo2,
            &mut weapon3,
            &mut ammo3,
        );
        player_class.weapons[0].id =
            num_traits::FromPrimitive::from_u8(weapon1).unwrap_or_default();
        player_class.weapons[0].ammo = ammo1;
        player_class.weapons[1].id =
            num_traits::FromPrimitive::from_u8(weapon2).unwrap_or_default();
        player_class.weapons[1].ammo = ammo2;
        player_class.weapons[2].id =
            num_traits::FromPrimitive::from_u8(weapon3).unwrap_or_default();
        player_class.weapons[2].ammo = ammo3;
        player_class
    }

    /// แสดงหน้าต่างกล่องข้อความโต้ตอบ (Dialog) บนหน้าจอเกมของผู้เล่น
    #[must_use]
    pub fn show_dialog(
        &self,
        dialog: i32,
        style: DialogStyle,
        title: &str,
        body: &str,
        button1: &str,
        button2: &str,
    ) -> bool {
        dialogs::functions::Dialog_Show(self, dialog, style as i32, title, body, button1, button2)
    }

    /// อ้างอิงรหัสไอดีไดอะล็อกหน้าต่างข้อความโต้ตอบ ที่ปรากฏค้างอยู่บนจอผู้เล่นขณะนี้
    #[must_use]
    pub fn get_dialog_id(&self) -> i32 {
        functions::Player_GetDialog(self)
    }

    /// บังคับซ่อนปิดหน้าต่างโต้ตอบ (Dialog Box) แบบกะทันหัน
    #[must_use]
    pub fn hide_dialog(&self) -> bool {
        dialogs::functions::Dialog_Hide(self)
    }

    /// ดึงพารามิเตอร์ข้อมูลปัจจุบันจากหน้าต่าง Dialog ที่เปิดค้างอยู่
    #[must_use]
    pub fn get_dialog_data(&self) -> Option<DialogData> {
        let mut id = 0;
        let mut style = 0;
        let mut title = String::new();
        let mut body = String::new();
        let mut button1 = String::new();
        let mut button2 = String::new();

        if functions::Player_GetDialogData(
            self,
            &mut id,
            &mut style,
            &mut title,
            128,
            &mut body,
            1024,
            &mut button1,
            64,
            &mut button2,
            64,
        ) {
            Some(DialogData {
                id,
                style: num_traits::FromPrimitive::from_i32(style).unwrap_or(DialogStyle::MsgBox),
                title,
                body,
                button1,
                button2,
            })
        } else {
            None
        }
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Player_GetID(self)
    }

    #[must_use]
    pub fn from_id(player_id: i32) -> Option<Player> {
        functions::Player_FromID(player_id)
    }

    /// ดึงเมนูที่ผู้เล่นกำลังเปิดโชว์ค้างดูอยู่
    #[must_use]
    pub fn get_menu(&self) -> Option<Menu> {
        functions::Player_GetMenu(self)
    }

    /// สั่งผู้เล่นเข้าสู่โหมดการแก้ไขออบเจกต์หน้าต่างขยับตามทิศทางเมาส์
    #[must_use]
    pub fn edit_object(&self, object: &Object) -> bool {
        objects::functions::Object_BeginEditing(self, object)
    }

    /// ให้เคอร์เซอร์เมาส์แสดงผลขึ้นเพื่อใช้สำหรับการเลือกคลิกจิ้มตัวออบเจกต์
    #[must_use]
    pub fn select_object(&self) -> bool {
        objects::functions::Object_BeginSelecting(self)
    }

    /// บังคับให้ผู้เล่นต้องจบรอบจบสิ้นการแก้ไข Object (ออกจากโหมดแก้ไข)
    #[must_use]
    pub fn end_object_editing(&self) -> bool {
        objects::functions::Object_EndEditing(self)
    }

    /// เสกแบบจำลองออบเจกต์ให้ปรากฏผุดขึ้นมาเฉพาะสายตาของผู้เล่นคนนี้คนเดียว (Player Object)
    #[must_use]
    pub fn create_player_object(
        &self,
        model_id: i32,
        position: Vector3,
        rotation: Vector3,
        draw_distance: f32,
    ) -> Option<PlayerObject> {
        let mut _id = -1;
        objects::functions::PlayerObject_Create(
            self,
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

    /// ทำลายออบเจกต์เฉพาะส่วนตัวของผู้เล่น (Player Object)
    #[must_use]
    pub fn destroy_player_object(&self, object: PlayerObject) -> bool {
        objects::functions::PlayerObject_Destroy(self, &object)
    }

    /// ให้ผู้เล่นใช้เมาส์จับขยับออบเจกต์ที่เป็นของตัวเองและไม่มีใครเห็นด้วย
    #[must_use]
    pub fn edit_player_object(&self, object: &PlayerObject) -> bool {
        objects::functions::PlayerObject_BeginEditing(self, object)
    }

    /// ค้นหาออบเจกต์ที่มีเจ้าของเป็นคนนี้ด้วยหมายเลขอ้างอิง
    #[must_use]
    pub fn get_player_object_from_id(&self, id: i32) -> Option<PlayerObject> {
        objects::functions::PlayerObject_FromID(self, id)
    }

    /// วาดข้อความกราฟิก (Textdraw) แปะติดมุมเจาะจงเฉพาะหน้าจอของผู้เล่น
    #[must_use]
    pub fn create_player_text_draw(&self, position: Vector2, text: &str) -> Option<PlayerTextDraw> {
        let mut _id = 0;
        textdraws::functions::PlayerTextDraw_Create(self, position.x, position.y, text, &mut _id)
    }

    /// ทำลายกรอบกราฟิกข้อความ Textdraw ส่วนตัวคนนี้ทิ้งไป
    #[must_use]
    pub fn player_text_draw_destroy(&self, textdraw: &PlayerTextDraw) -> bool {
        textdraws::functions::PlayerTextDraw_Destroy(self, textdraw)
    }

    #[must_use]
    pub fn create_player_text_label_on_player(
        &self,
        attached_player: &Player,
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        los: bool,
    ) -> Option<PlayerTextLabel> {
        let mut _id = 0;
        textlabels::functions::PlayerTextLabel_Create(
            self,
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            attached_player,
            &Vehicle::new(std::ptr::null()),
            los,
            &mut _id,
        )
    }

    #[must_use]
    pub fn create_player_text_label_on_vehicle(
        &self,
        attached_vehicle: &Vehicle,
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        los: bool,
    ) -> Option<PlayerTextLabel> {
        let mut _id = 0;
        textlabels::functions::PlayerTextLabel_Create(
            self,
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            &Player::new(std::ptr::null()),
            attached_vehicle,
            los,
            &mut _id,
        )
    }

    #[must_use]
    /// เสกสร้างป้ายข้อความ 3 มิติลอยอยู่ตรงตำแหน่ง ให้มองเห็นได้แค่คนเดียว
    pub fn create_player_text_label(
        &self,
        text: &str,
        colour: Colour,
        position: Vector3,
        draw_distance: f32,
        los: bool,
    ) -> Option<PlayerTextLabel> {
        let mut _id = 0;
        textlabels::functions::PlayerTextLabel_Create(
            self,
            text,
            colour.rgba(),
            position.x,
            position.y,
            position.z,
            draw_distance,
            &Player::new(std::ptr::null()),
            &Vehicle::new(std::ptr::null()),
            los,
            &mut _id,
        )
    }

    #[must_use]
    /// ทำลายลบป้ายข้อความ 3 มิติที่เป็นของเพลเยอร์นี้ทิ้งจากการแสดงผล
    pub fn delete_player_text_label(&self, textlabel: PlayerTextLabel) -> bool {
        textlabels::functions::PlayerTextLabel_Destroy(self, &textlabel)
    }

    /// ตรวจว่าตัวผู้เล่นกำลังยืนเลือกปรับแต่งยานพาหนะอยู่ในอู่ Mod Shop ไหม
    #[must_use]
    pub fn is_player_in_mod_shop(&self) -> bool {
        functions::Player_IsInModShop(self)
    }

    #[must_use]
    /// เช็คสถานะการเปิดใช้งานไซเรนของยานพาหนะที่ผู้เล่นขับอยู่
    pub fn get_player_siren_state(&self) -> i32 {
        functions::Player_GetSirenState(self)
    }

    #[must_use]
    /// ตรวจเช็คสถานะฐานล้อหรือปีกการร่อนลงจอดของเครื่องบินที่ผู้เล่นใช้
    pub fn get_player_landing_gear_state(&self) -> i32 {
        functions::Player_GetLandingGearState(self)
    }

    #[must_use]
    /// วัดองศาหัวพ่นไอพ่นของเครื่องบินนักสู้ Hydra ที่คนคนนี้กำลังบังคับอยู่
    pub fn get_player_hydra_reactor_angle(&self) -> u32 {
        functions::Player_GetHydraReactorAngle(self)
    }

    #[must_use]
    /// ดึงความเร็วของขบวนรถไฟที่คนนี้เป็นผู้บังคับควบคุม
    pub fn get_player_train_speed(&self) -> f32 {
        functions::Player_GetTrainSpeed(self)
    }

    /// สรุปภาพรวมสถิติเครือข่ายแพ็กเก็จข้อมูลเชิงลึกของผู้เล่น
    #[must_use]
    pub fn get_net_stats(&self) -> String {
        let mut output = String::new();
        functions::Player_GetNetworkStats(self, &mut output, MAX_NET_STATS_LEN);
        output
    }

    /// ประติดประต่อเลขที่อยู่ IP คู่กับ Port ของผู้เล่นผู้นี้
    #[must_use]
    pub fn net_stats_get_ip_port(&self) -> String {
        let mut output = String::new();
        functions::Player_NetStatsGetIpPort(self, &mut output, MAX_IP_PORT_LEN);
        output
    }

    /// ติดตั้่งสวมใส่ออบเจกต์สิ่งของทับเข้าผสานไปกับกระดูกตัวละครผู้เล่นเลย
    #[must_use]
    pub fn set_attached_object(&self, index: i32, attachment: ObjectAttachmentSlotData) -> bool {
        functions::Player_SetAttachedObject(
            self,
            index,
            attachment.model,
            attachment.bone,
            attachment.offset.x,
            attachment.offset.y,
            attachment.offset.z,
            attachment.rotation.x,
            attachment.rotation.y,
            attachment.rotation.z,
            attachment.scale.x,
            attachment.scale.y,
            attachment.scale.z,
            attachment.colour1.argb(),
            attachment.colour2.argb(),
        )
    }

    /// ตามหาข้อมูลพาราเมทริกของออบเจกต์ใน Slot สวมใส่ติดตัวผู้เล่น
    #[must_use]
    pub fn get_attached_object(&self, index: i32) -> ObjectAttachmentSlotData {
        let mut attachment = ObjectAttachmentSlotData::default();
        let mut colour1 = 0;
        let mut colour2 = 0;
        functions::Player_GetAttachedObject(
            self,
            index,
            &mut attachment.model,
            &mut attachment.bone,
            &mut attachment.offset.x,
            &mut attachment.offset.y,
            &mut attachment.offset.z,
            &mut attachment.rotation.x,
            &mut attachment.rotation.y,
            &mut attachment.rotation.z,
            &mut attachment.scale.x,
            &mut attachment.scale.y,
            &mut attachment.scale.z,
            &mut colour1,
            &mut colour2,
        );
        attachment.colour1 = Colour::from_argb(colour1 as u32);
        attachment.colour2 = Colour::from_argb(colour2 as u32);
        attachment
    }

    /// ตรวจสอบว่าผู้เล่นใช้การเข้าเกมผ่าน Open.mp Launcher อย่างเป็นทางการหรือไม่
    #[must_use]
    pub fn is_using_omp(&self) -> bool {
        functions::Player_IsUsingOmp(self)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let player_id = self.get_id();
        queue_api_call(Box::new(move || {
            let player = if let Some(player) = Self::from_id(player_id) {
                player
            } else {
                log::error!("player with id={player_id} not found");
                return;
            };
            callback(player);
        }));
    }
}

/// สไตล์รูปแบบไอคอนแผนที่
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum MapIconStyle {
    Local,
    Global,
    LocalCheckpoint,
    GlobalCheckpoint,
}

/// ตัวเกมและซอฟต์แวร์ Client Versions
#[repr(u8)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ClientVersion {
    Samp037,
    Samp03dl,
    Openmp,
}

/// รูปแบบการตวัดทิศทางกล้องของผู้เล่น
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerCameraCutType {
    Cut,
    Move,
}

/// สถานะการตอบกลับเมื่อพยายามเปลี่ยนป้ายชื่อของเพลเยอร์
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerNameStatus {
    /// เปลี่ยนสำเร็จ ไม่มีคนซ้ำ
    Updated,
    /// ชื่อนี้มีคนใช้งานเล่นอยู่ในเซิร์ฟเวอร์ก่อนแล้ว
    Taken,
    /// ไวยากรณ์ของป้ายชื่อไม่รองรับ (อาจมีอักขระพิเศษเกินรูปแบบที่กำหนด)
    Invalid,
}

impl From<i32> for PlayerNameStatus {
    fn from(value: i32) -> Self {
        match value {
            0 => PlayerNameStatus::Updated,
            1 => PlayerNameStatus::Taken,
            _ => PlayerNameStatus::Invalid,
        }
    }
}

/// โหมดการซิงโครไนซ์รูปแบบภาพเคลื่อนไหวแอนิเมชัน
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerAnimationSyncType {
    /// เห็นเฉพาะตน ไม่ซิงค์ไปยังหน้าจอผู้เล่นใดเลย
    NoSync,
    Sync,
    /// จะไม่ทำงานบนร่างผู้เล่นที่โดนใส่เอง แต่จะบังคับใช้เฉพาะกับทุกคนในระยะรัศมีสตรีมมิ่งที่มองเห็น (คล้ายบอททำแอนิเมชัน)
    SyncOthers,
}

/// รายละเอียดบรรจุกระสุนพร้อมปืนในสล็อตอาวุธ
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct WeaponSlotData {
    /// หมายเลขชิดปืนอ้างอิง
    pub id: PlayerWeapon,
    /// จำนวนกระสุนสำรอง
    pub ammo: u32,
}

impl WeaponSlotData {
    #[must_use]
    pub fn new(id: PlayerWeapon, ammo: u32) -> Self {
        Self { id, ammo }
    }
}

/// ตัวอ้างอิงดัชนีภาพเคลื่อนไหวและท่าทางการออกท่วงท่า
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerAnimationData {
    pub id: u16,
    /// ธงเซ็ตภาพลักษณ์ของการประมวลเล่น Animation
    /// `FREEZE_FLAG` -> 0b0000000000000100
    /// `LOCK_X_FLAG` -> 0b0010000000000
    /// `LOCK_Y_FLAG` -> 0b0001000000000
    /// `LOOP_FLAG` -> 0b0000100000000
    pub flags: u16,
}

/// สกิลและชั้นเชิงการต่อสู้เตะต่อยมือเปล่า
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerFightingStyle {
    Normal = 4,
    Boxing = 5,
    KungFu = 6,
    KneeHead = 7,
    GrabKick = 15,
    Elbow = 16,
}

/// สภาวะลักษณาการของผู้เล่น (Player State)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerState {
    None = 0,
    OnFoot = 1,
    Driver = 2,
    Passenger = 3,
    ExitVehicle = 4,
    EnterVehicleDriver = 5,
    EnterVehiclePassenger = 6,
    Wasted = 7,
    Spawned = 8,
    Spectating = 9,
}

impl From<i32> for PlayerState {
    fn from(value: i32) -> Self {
        match value {
            1 => PlayerState::OnFoot,
            2 => PlayerState::Driver,
            3 => PlayerState::Passenger,
            4 => PlayerState::ExitVehicle,
            5 => PlayerState::EnterVehicleDriver,
            6 => PlayerState::EnterVehiclePassenger,
            7 => PlayerState::Wasted,
            8 => PlayerState::Spawned,
            9 => PlayerState::Spectating,
            _ => PlayerState::None,
        }
    }
}

/// ระดับพัฒนาการในการจับยิงอาวุธยุทโธปกรณ์ต่างๆ ของตัวละคร
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerWeaponSkill {
    Pistol,
    SilencedPistol,
    DesertEagle,
    Shotgun,
    SawnOff,
    Spas12,
    Uzi,
    Mp5,
    Ak47,
    M4,
    Sniper,
}

/// รายการแอคชันการกระทำพิเศษทั้งหมดของผู้เล่น (Special Actions)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerSpecialAction {
    /// ล้างและยกเลิกแอ็กชันพิเศษทั้งหมด
    None,
    /// ตรวจจับว่าผู้เล่นยืนย่อเข่า (Crouch) อยู่หรือไม่
    Duck,
    /// สวมใส่และบินด้วย Jetpack
    Jetpack,
    /// ตรวจจับว่าผู้เล่นกำลังเล่นแอนิเมชันเปิดประตูขึ้นรถ
    EnterVehicle,
    /// ตรวจจับว่าผู้เล่นกำลังเล่นแอนิเมชันเปิดประตูลงจากรถ
    ExitVehicle,
    /// ออกลีลาท่าเต้นที่ 1
    Dance1,
    /// ออกลีลาท่าเต้นที่ 2
    Dance2,
    /// ออกลีลาท่าเต้นที่ 3
    Dance3,
    /// ออกลีลาท่าเต้นที่ 4
    Dance4,
    /// บังคับให้ผู้เล่นยกมือยอมจำนน (Hands Up)
    HandsUp = 10,
    /// เล่นท่าทางกำลังคุยโทรศัพท์มือถือ
    Cellphone,
    /// ตรวจจับผู้เล่นว่ากำลังนั่งอยู่หรือไม่
    Sitting,
    /// บังคับให้ผู้เล่นหยุดการใช้งานคุยโทรศัพท์มือถือ
    StopCellphone,
    /// ถือขวดเบียร์และเพิ่มระดับความเมา (Drunk Level) เมื่อใช้งาน
    Beer = 20,
    /// มอบซิการ์ให้ผู้เล่นคาบสูบ
    Smoke,
    /// ถือขวดไวน์เพื่อใช้ดื่มสร้างความเมา
    Wine,
    /// ถือขวดน้ำอัดลม Sprunk เพื่อใช้ดื่ม
    Sprunk,
    /// สั่งใส่กุญแจมือไพล่หลัง (ใช้ไม่ได้กับสกิน CJ)
    Cuffed,
    /// บังคับเล่นท่าทางกำลังแบกของ (Carrying) ทำให้ไม่สามารถวิ่ง กระโดด หรือต่อยได้ (ใช้ไม่ได้กับสกิน CJ)
    Carry,
    /// เล่นแอนิเมชันยืนปัสสาวะพร้อมเอฟเฟกต์ฉี่
    Pissing = 68,
}

/// ข้อมูลการทรงตัวยืนเหยียบเกาะบนหลังคารถ (Surfing)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerSurfingData {
    pub surftype: i32,
    pub id: i32,
    pub offset: Vector3,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerKeyData {
    pub keys: u32,
    pub up_down: i16,
    pub left_right: i16,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, Default)]
pub struct PlayerBulletData {
    pub origin: Vector3,
    pub hit_pos: Vector3,
    pub offset: Vector3,
    pub weapon: PlayerWeapon,
    pub hit_type: PlayerBulletHitType,
    pub hit_id: u16,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, Default)]
pub enum PlayerBulletHitType {
    #[default]
    None,
    Player = 1,
    Vehicle = 2,
    Object = 3,
    PlayerObject = 4,
}

#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum SpectateType {
    None,
    Vehicle,
    Player,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerSpectateData {
    pub spectating: bool,
    pub spectate_id: i32,
    pub spectate_type: SpectateType,
}

#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PlayerSpectateMode {
    Normal = 1,
    Fixed,
    Side,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PlayerAimData {
    pub cam_front_vector: Vector3,
    pub cam_pos: Vector3,
    pub aim_z: f32,
    pub cam_zoom: f32,
    pub aspect_ratio: f32,
    pub weapon_state: PlayerWeaponState,
    pub cam_mode: u8,
}

#[repr(C)]
#[derive(PartialEq, Clone, Debug, Default)]
pub struct DialogData {
    pub id: i32,
    pub style: DialogStyle,
    pub title: String,
    pub body: String,
    pub button1: String,
    pub button2: String,
}

#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive)]
pub enum PlayerWeaponState {
    Unknown = -1,
    NoBullets,
    LastBullet,
    MoreBullets,
    Reloading,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum BodyPart {
    #[default]
    Torso = 3,
    Groin,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    Head,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum PlayerClickSource {
    #[default]
    Scoreboard,
}

pub type WeaponSlots = StaticArray<WeaponSlotData, 13>;

#[repr(u8)]
#[derive(PartialEq, Copy, Clone, Default, Debug, num_derive::FromPrimitive)]
pub enum PlayerWeapon {
    #[default]
    Fist,
    BrassKnuckle,
    GolfClub,
    NiteStick,
    Knife,
    Bat,
    Shovel,
    PoolStick,
    Katana,
    Chainsaw,
    Dildo,
    Dildo2,
    Vibrator,
    Vibrator2,
    Flower,
    Cane,
    Grenade,
    Teargas,
    Moltov,
    Colt45 = 22,
    Silenced,
    Deagle,
    Shotgun,
    Sawedoff,
    Shotgspa,
    UZI,
    MP5,
    AK47,
    M4,
    TEC9,
    Rifle,
    Sniper,
    RocketLauncher,
    HeatSeeker,
    FlameThrower,
    Minigun,
    Satchel,
    Bomb,
    SprayCan,
    FireExtinguisher,
    Camera,
    NightVisGoggles,
    ThermalGoggles,
    Parachute,
    Vehicle = 49,
    Heliblades,
    Explosion,
    Drown = 53,
    Collision,
    End,
    Connect = 200,
    Disconnect,
    Suicide = 255,
}

/// ค่าคงที่ของปุ่มกดบนคีย์บอร์ดและจอยสติ๊กของผู้เล่นปรุงแต่ง (Player Keys)
pub mod PlayerKeys {
    pub const ACTION: u32 = 1;
    pub const CROUCH: u32 = 2;
    pub const FIRE: u32 = 4;
    pub const SPRINT: u32 = 8;
    pub const SECONDARY_ATTACK: u32 = 16;
    pub const JUMP: u32 = 32;
    pub const LOOK_RIGHT: u32 = 64;
    pub const HANDBRAKE: u32 = 128;
    pub const LOOK_LEFT: u32 = 256;
    pub const SUBMISSION: u32 = 512;
    pub const LOOK_BEHIND: u32 = 512;
    pub const WALK: u32 = 1024;
    pub const ANALOG_UP: u32 = 2048;
    pub const ANALOG_DOWN: u32 = 4096;
    pub const ANALOG_LEFT: u32 = 8192;
    pub const ANALOG_RIGHT: u32 = 16384;
    pub const YES: u32 = 65536;
    pub const NO: u32 = 131072;
    pub const CTRL_BACK: u32 = 262144;
    pub const UP: i32 = -128;
    pub const DOWN: i32 = 128;
    pub const LEFT: i32 = -128;
    pub const RIGHT: i32 = 128;
}

#[cfg(test)]
mod tests {
    use super::{BodyPart, PlayerClickSource, PlayerState, PlayerWeapon};
    use num_traits::FromPrimitive;

    #[test]
    fn body_part_valid_and_invalid_values() {
        assert_eq!(BodyPart::from_i32(3), Some(BodyPart::Torso));
        assert_eq!(BodyPart::from_i32(9), Some(BodyPart::Head));
        assert_eq!(BodyPart::from_i32(0).unwrap_or_default(), BodyPart::Torso);
        assert_eq!(BodyPart::from_i32(99).unwrap_or_default(), BodyPart::Torso);
    }

    #[test]
    fn player_click_source_invalid_defaults() {
        assert_eq!(
            PlayerClickSource::from_i32(0),
            Some(PlayerClickSource::Scoreboard)
        );
        assert_eq!(
            PlayerClickSource::from_i32(42).unwrap_or_default(),
            PlayerClickSource::Scoreboard
        );
    }

    #[test]
    fn player_weapon_and_state_invalid_defaults() {
        assert_eq!(
            PlayerWeapon::from_i32(999).unwrap_or_default(),
            PlayerWeapon::Fist
        );
        assert_eq!(PlayerState::from(999), PlayerState::from(0));
    }
}
