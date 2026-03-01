pub mod events;
pub mod functions;

pub use functions::load_functions;

use crate::players::Player;
use crate::runtime::queue_api_call;
use crate::types::animationdata::AnimationData;
use crate::types::vector::Vector3;

use std::ffi::c_void;

/// โครงสร้างหลักประจําออบเจกต์ตัวละคร NPC (Actor)
pub struct Actor {
    handle: *const c_void,
}

impl Actor {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างตัวละคร Actor ประดับฉากในเกม
    /// Actor ทำหน้าที่คล้าย NPC แต่มันไม่ได้เชื่อมต่อเป็น User และไม่กินโควตาช่องผู้เล่นในเซิร์ฟเวอร์
    #[must_use]
    pub fn create_actor(skin: i32, pos: Vector3, angle: f32) -> Option<Actor> {
        let mut _id: i32 = 0;
        functions::Actor_Create(skin, pos.x, pos.y, pos.z, angle, &mut _id)
    }

    /// ลบตัวละคร Actor ออกจากเซิร์ฟเวอร์
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(move |actor| {
            functions::Actor_Destroy(&actor);
        }));
    }

    /// ตรวจสอบว่า Actor โผล่ขึ้นมาให้ผู้เล่นเป้าหมายเห็นหรือยัง (Streamed In)
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::Actor_IsStreamedInFor(self, player)
    }

    /// โยกย้าย Actor ไปสิงสถิตในโลกส่วนตัว (Virtual World) ตามหมายเลขที่ระบุ
    #[must_use]
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::Actor_SetVirtualWorld(self, virtual_world)
    }

    /// สืบค้น Virtual World ที่ Actor ตัวนั้นอาศัยอยู่
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Actor_GetVirtualWorld(self)
    }

    /// สั่งให้ Actor แสดงท่าทางอนิเมชั่น (Animation)
    #[must_use]
    pub fn apply_animation(&self, animation_data: AnimationData) -> bool {
        functions::Actor_ApplyAnimation(
            self,
            &animation_data.get_animation_library(),
            &animation_data.get_name(),
            animation_data.delta,
            animation_data.looping,
            animation_data.lock_x,
            animation_data.lock_y,
            animation_data.freeze,
            animation_data.time,
        )
    }

    /// ลบล้างท่าทีอนิเมชั่นทั้งหมดและกลับสู่ท่ายืนปกติ
    #[must_use]
    pub fn clear_animations(&self) -> bool {
        functions::Actor_ClearAnimations(self)
    }

    /// กำหนดตำแหน่งพิกัดจุดยืนใหม่ให้ Actor
    pub fn set_pos(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |actor| {
            functions::Actor_SetPos(&actor, pos.x, pos.y, pos.z);
        }));
    }

    /// ดึงตัวเลขตำแหน่งปัจจุบันของ Actor บนโลกเกม
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut position = Vector3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        functions::Actor_GetPos(self, &mut position.x, &mut position.y, &mut position.z);
        position
    }

    /// กำหนดทิศทางการหันหน้าของตัวละคร
    #[must_use]
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::Actor_SetFacingAngle(self, angle)
    }

    /// ดึงองศามุมหันหน้าของ Actor
    #[must_use]
    pub fn get_facing_angle(&self) -> f32 {
        functions::Actor_GetFacingAngle(self)
    }

    /// กำหนดค่าพลังหลอดเลือด
    pub fn set_health(&self, health: f32) {
        self.defer_api_call(Box::new(move |actor| {
            functions::Actor_SetHealth(&actor, health);
        }));
    }

    /// ตรวจสอบเลือดคงเหลือล่าสุด
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::Actor_GetHealth(self)
    }

    /// เปิดโหมดอมตะให้ Actor (ยิงไม่เข้า)
    #[must_use]
    pub fn set_invulnerable(&self, invulnerable: bool) -> bool {
        functions::Actor_SetInvulnerable(self, invulnerable)
    }

    /// ตรวจสอบว่า Actor ปัจจุบันอมตะอยู่หรือไม่
    #[must_use]
    pub fn is_invulnerable(&self) -> bool {
        functions::Actor_IsInvulnerable(self)
    }

    /// เปลี่ยนชุดหรือโมเดลตัวละคร Actor (Skin ID)
    #[must_use]
    pub fn set_skin(&self, skin: i32) -> bool {
        functions::Actor_SetSkin(self, skin)
    }

    /// ดึงเลขไอดีชุดของตัวละคร
    #[must_use]
    pub fn get_skin(&self) -> i32 {
        functions::Actor_GetSkin(self)
    }

    /// ตรวจสอบสถานะว่า Actor กำลังเล่นท่าทีอนิเมชั่นชุดใดอยู่
    #[must_use]
    pub fn get_animation(&self) -> AnimationData {
        let (
            mut animation_library,
            mut animation_name,
            mut delta,
            mut animloop,
            mut lock_x,
            mut lock_y,
            mut freeze,
            mut time,
        ) = Default::default();

        functions::Actor_GetAnimation(
            self,
            &mut animation_library,
            16,
            &mut animation_name,
            24,
            &mut delta,
            &mut animloop,
            &mut lock_x,
            &mut lock_y,
            &mut freeze,
            &mut time,
        );

        AnimationData::new(
            delta,
            animloop,
            lock_x,
            lock_y,
            freeze,
            time,
            &animation_library,
            &animation_name,
        )
    }

    /// ดึงข้อมูลจุดตั้งต้นครั้งแรกที่ Actor ตัวนี้ลืมตาดูโลก (Spawn Info)
    #[must_use]
    pub fn get_spawn_info(&self) -> ActorSpawnData {
        let mut spawn_data = ActorSpawnData::default();
        functions::Actor_GetSpawnInfo(
            self,
            &mut spawn_data.position.x,
            &mut spawn_data.position.y,
            &mut spawn_data.position.z,
            &mut spawn_data.facing_angle,
            &mut spawn_data.skin,
        );
        spawn_data
    }

    /// ดึงไอดีที่ใช้อ้างอิงถึง Actor Object นี้
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Actor_GetID(self)
    }

    /// ดึงก้อนข้อมูลเชื่อมโยง Actor จากเลขไอดีตามสั่ง
    #[must_use]
    pub fn from_id(actorid: i32) -> Option<Actor> {
        functions::Actor_FromID(actorid)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self)>) {
        let actor_id = self.get_id();
        queue_api_call(Box::new(move || {
            let actor = if let Some(actor) = Self::from_id(actor_id) {
                actor
            } else {
                log::error!("actor with id={actor_id} not found");
                return;
            };
            callback(actor);
        }));
    }
}

/// ชุดข้อมูลตำแหน่งและการระบุทรงของช่วงเวลาตั้งเริ่มเกิด
#[derive(Copy, Clone, Debug, Default)]
#[repr(C)]
pub struct ActorSpawnData {
    pub position: Vector3,
    pub facing_angle: f32,
    pub skin: i32,
}
