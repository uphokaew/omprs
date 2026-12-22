//! NPC Management — สร้างและควบคุมตัวละครจำลอง (NPC bots)
//!
//! นำเสนอเครื่องมือห่อหุ้มในฝั่งภาษา Rust (High-level Rust wrapper)
//! เพื่อให้นักพัฒนาสามารถควบคุม เรียกค่า หรือปรับแก้พฤติกรรมของ NPC ได้อย่างไร้รอยต่อ

pub mod events;
pub mod functions;

use crate::players::Player;
use crate::vehicles::Vehicle;
use std::os::raw::c_void;

pub use functions::load_functions;

/// โครงสร้างข้อมูลสำหรับอ้างอิง NPC handle ภายในเซิร์ฟเวอร์
#[derive(Clone, Copy)]
pub struct NPC {
    handle: *const c_void,
}

impl NPC {
    /// สร้างอินสแตนซ์ใหม่ของ NPC
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// ดึงพอยน์เตอร์ดิบภายในออบเจกต์
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    /// เชื่อมต่อ NPC bot เข้าสู่เซิร์ฟเวอร์ (รูปแบบโหลดสคริปต์ดั้งเดิม)
    ///
    /// `name` — ชื่อที่จะแสดงใน scoreboard  
    /// `script` — ชื่อ NPC script file (.rec) ที่จะโหลด
    ///
    /// คืนค่า `true` หากเชื่อมต่อสำเร็จ
    #[must_use]
    pub fn connect(name: &str, script: &str) -> bool {
        functions::NPC_Connect(name, script)
    }

    /// สร้าง NPC ตัวใหม่ขึ้นมาบนระบบหน่วยความจำเซิร์ฟเวอร์
    ///
    /// `name` — ชื่อของ NPC
    /// `id` — ตัวแปรอ้างอิงที่จะได้รับ ID ของ NPC กลับคืนมา
    #[must_use]
    pub fn create(name: &str, id: &mut i32) -> Option<Self> {
        functions::NPC_Create(name, id)
    }

    /// ทำลายตัวละคร NPC และปลดปล่อยหน่วยความจำออกจากเซิร์ฟเวอร์
    pub fn destroy(&self) -> bool {
        functions::NPC_Destroy(self)
    }

    /// อ้างอิงตัวละคร NPC จากค่า ID
    #[must_use]
    pub fn from_id(id: i32) -> Option<Self> {
        functions::NPC_FromID(id)
    }

    /// ดึงค่า ID ของ NPC
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::NPC_GetID(self)
    }

    /// ตรวจสอบว่า NPC ตัวนี้ยังเป็นออบเจกต์ที่ถูกต้องและรันงานอยู่บนเซิร์ฟเวอร์หรือไม่
    #[must_use]
    pub fn is_valid(&self) -> bool {
        functions::NPC_IsValid(self)
    }

    /// ดึงออบเจกต์ผู้เล่น (`Player`) ที่ผูกติดกับการทำงานของ NPC
    #[must_use]
    pub fn get_player(&self) -> Option<Player> {
        functions::NPC_GetPlayer(self)
    }

    /// สั่งให้ NPC ปรากฏตัว (Spawn) ลงบนแผนที่
    pub fn spawn(&self) -> bool {
        functions::NPC_Spawn(self)
    }

    /// สั่งให้ NPC เกิดใหม่ (Respawn)
    pub fn respawn(&self) -> bool {
        functions::NPC_Respawn(self)
    }

    /// ตั้งค่าตำแหน่งพิกัด (X, Y, Z) ของ NPC
    pub fn set_pos(&self, x: f32, y: f32, z: f32) -> bool {
        functions::NPC_SetPos(self, x, y, z)
    }

    /// ดึงพิกัดตำแหน่ง (X, Y, Z) ของ NPC ออกมาทาง Out-parameters
    pub fn get_pos(&self, x: &mut f32, y: &mut f32, z: &mut f32) -> bool {
        functions::NPC_GetPos(self, x, y, z)
    }

    /// ตั้งค่าพิกัดการหมุน (rx, ry, rz) ของ NPC
    pub fn set_rot(&self, rx: f32, ry: f32, rz: f32) -> bool {
        functions::NPC_SetRot(self, rx, ry, rz)
    }

    /// ดึงพิกัดการหมุน (rx, ry, rz) ของ NPC ออกมาทาง Out-parameters
    pub fn get_rot(&self, rx: &mut f32, ry: &mut f32, rz: &mut f32) -> bool {
        functions::NPC_GetRot(self, rx, ry, rz)
    }

    /// ตั้งค่ามุมหันหน้า (Facing Angle) ของ NPC
    pub fn set_facing_angle(&self, angle: f32) -> bool {
        functions::NPC_SetFacingAngle(self, angle)
    }

    /// ดึงค่ามุมหันหน้าของ NPC
    pub fn get_facing_angle(&self, angle: &mut f32) -> bool {
        functions::NPC_GetFacingAngle(self, angle)
    }

    /// ปรับตั้ง Virtual World ที่ NPC อาศัยอยู่
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::NPC_SetVirtualWorld(self, virtual_world)
    }

    /// ดึงหมายเลข Virtual World ของ NPC
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::NPC_GetVirtualWorld(self)
    }

    /// ปรับตั้ง Interior (ภายในอาคาร) ที่ NPC อาศัยอยู่
    pub fn set_interior(&self, interior: i32) -> bool {
        functions::NPC_SetInterior(self, interior)
    }

    /// ดึงหมายเลข Interior ของ NPC
    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::NPC_GetInterior(self)
    }

    /// สั่งให้ NPC เคลื่อนที่ไปยังพิกัดเป้าหมาย
    pub fn move_to(
        &self,
        x: f32,
        y: f32,
        z: f32,
        move_type: i32,
        move_speed: f32,
        stop_range: f32,
    ) -> bool {
        functions::NPC_Move(self, x, y, z, move_type, move_speed, stop_range)
    }

    /// สั่งให้ NPC เคลื่อนที่ไล่ล่าหรือติดตามผู้เล่น
    pub fn move_to_player(
        &self,
        player: &Player,
        move_type: i32,
        move_speed: f32,
        stop_range: f32,
        pos_check_update_delay: i32,
        auto_restart: bool,
    ) -> bool {
        functions::NPC_MoveToPlayer(
            self,
            player,
            move_type,
            move_speed,
            stop_range,
            pos_check_update_delay,
            auto_restart,
        )
    }

    /// สั่งให้ NPC หยุดเคลื่อนที่
    pub fn stop_move(&self) -> bool {
        functions::NPC_StopMove(self)
    }

    /// ตรวจสอบว่า NPC กำลังเคลื่อนที่อยู่หรือไม่
    #[must_use]
    pub fn is_moving(&self) -> bool {
        functions::NPC_IsMoving(self)
    }

    /// ตั้งค่าโมเดลสกินเสื้อผ้า (Skin model) ของ NPC
    pub fn set_skin(&self, model: i32) -> bool {
        functions::NPC_SetSkin(self, model)
    }

    /// ตรวจสอบว่า NPC ตัวนี้แสดงผลบนหน้าจอของผู้เล่นเป้าหมายหรือไม่
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::NPC_IsStreamedIn(self, player)
    }

    /// ตรวจสอบว่า NPC ตัวนี้แสดงผลบนหน้าจอของผู้เล่นคนใดคนหนึ่งหรือไม่
    #[must_use]
    pub fn is_any_streamed_in(&self) -> bool {
        functions::NPC_IsAnyStreamedIn(self)
    }

    /// ค้นหา NPC IDs ทั้งหมดในเซิร์ฟเวอร์
    pub fn get_all(npcs: &mut [i32]) -> i32 {
        if npcs.is_empty() {
            return 0;
        }
        let len = npcs.len() as i32;
        functions::NPC_GetAll(&mut npcs[0], len)
    }

    /// ตั้งค่าความร้อน/พลังชีวิต (Health) ของ NPC
    pub fn set_health(&self, health: f32) -> bool {
        functions::NPC_SetHealth(self, health)
    }

    /// ดึงค่าพลังชีวิตของ NPC
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::NPC_GetHealth(self)
    }

    /// ตั้งค่าระดับเกราะป้องกัน (Armour) ของ NPC
    pub fn set_armour(&self, armour: f32) -> bool {
        functions::NPC_SetArmour(self, armour)
    }

    /// ดึงค่าระดับเกราะป้องกันของ NPC
    #[must_use]
    pub fn get_armour(&self) -> f32 {
        functions::NPC_GetArmour(self)
    }

    /// ตรวจสอบว่า NPC ตายแล้วหรือไม่
    #[must_use]
    pub fn is_dead(&self) -> bool {
        functions::NPC_IsDead(self)
    }

    /// ตั้งค่าเปิด/ปิดความคงกระพัน (Invulnerability - ยิงไม่เข้า) ของ NPC
    pub fn set_invulnerable(&self, toggle: bool) -> bool {
        functions::NPC_SetInvulnerable(self, toggle)
    }

    /// ตรวจสอบว่า NPC ตัวนี้มีสถานะคงกระพันอยู่หรือไม่
    #[must_use]
    pub fn is_invulnerable(&self) -> bool {
        functions::NPC_IsInvulnerable(self)
    }

    /// ตั้งค่าประเภทอาวุธที่ NPC ถือ
    pub fn set_weapon(&self, weapon: u8) -> bool {
        functions::NPC_SetWeapon(self, weapon)
    }

    /// ดึงค่า ID อาวุธของ NPC
    #[must_use]
    pub fn get_weapon(&self) -> u8 {
        functions::NPC_GetWeapon(self)
    }

    /// ตั้งค่าจำนวนกระสุนปืนทั้งหมดของ NPC
    pub fn set_ammo(&self, ammo: i32) -> bool {
        functions::NPC_SetAmmo(self, ammo)
    }

    /// ดึงจำนวนกระสุนทั้งหมดของ NPC
    #[must_use]
    pub fn get_ammo(&self) -> i32 {
        functions::NPC_GetAmmo(self)
    }

    /// ตั้งค่าจำนวนกระสุนที่บรรจุอยู่ในรังเพลิง/แม็กกาซีน (Clip) ปัจจุบัน
    pub fn set_ammo_in_clip(&self, ammo: i32) -> bool {
        functions::NPC_SetAmmoInClip(self, ammo)
    }

    /// ดึงจำนวนกระสุนในแม็กกาซีนปัจจุบันของ NPC
    #[must_use]
    pub fn get_ammo_in_clip(&self) -> i32 {
        functions::NPC_GetAmmoInClip(self)
    }

    /// สั่งเปิดหรือปิดความสามารถในการรีโหลดกระสุนปืน
    pub fn enable_reloading(&self, enable: bool) -> bool {
        functions::NPC_EnableReloading(self, enable)
    }

    /// ตรวจสอบว่าเปิดระบบรีโหลดกระสุนอยู่หรือไม่
    #[must_use]
    pub fn is_reload_enabled(&self) -> bool {
        functions::NPC_IsReloadEnabled(self)
    }

    /// ตรวจสอบว่า NPC กำลังอยู่ในขั้นตอนรีโหลดกระสุนหรือไม่
    #[must_use]
    pub fn is_reloading(&self) -> bool {
        functions::NPC_IsReloading(self)
    }

    /// ตั้งค่ากระสุนไม่จำกัด
    pub fn enable_infinite_ammo(&self, enable: bool) -> bool {
        functions::NPC_EnableInfiniteAmmo(self, enable)
    }

    /// ตรวจสอบว่าเปิดใช้กระสุนไม่จำกัดอยู่หรือไม่
    #[must_use]
    pub fn is_infinite_ammo_enabled(&self) -> bool {
        functions::NPC_IsInfiniteAmmoEnabled(self)
    }

    /// ดึงสถานะปัจจุบันของอาวุธที่ NPC ถืออยู่
    #[must_use]
    pub fn get_weapon_state(&self) -> i32 {
        functions::NPC_GetWeaponState(self)
    }

    /// จำลองการกดคีย์บอร์ดหรือปุ่มควบคุมให้กับ NPC
    pub fn set_keys(&self, up_and_down: u16, left_and_right: u16, keys: u16) -> bool {
        functions::NPC_SetKeys(self, up_and_down, left_and_right, keys)
    }

    /// ดึงสถานะคีย์หรือปุ่มควบคุมของ NPC ปัจจุบัน
    pub fn get_keys(
        &self,
        up_and_down: &mut u16,
        left_and_right: &mut u16,
        keys: &mut u16,
    ) -> bool {
        functions::NPC_GetKeys(self, up_and_down, left_and_right, keys)
    }

    /// ปรับตั้งระดับทักษะความเชี่ยวชาญของอาวุธสำหรับ NPC
    pub fn set_weapon_skill_level(&self, skill: u8, level: i32) -> bool {
        functions::NPC_SetWeaponSkillLevel(self, skill, level)
    }

    /// ดึงค่าระดับความเชี่ยวชาญของอาวุธ
    #[must_use]
    pub fn get_weapon_skill_level(&self, skill: i32) -> i32 {
        functions::NPC_GetWeaponSkillLevel(self, skill)
    }

    /// สั่งให้ NPC เริ่มโจมตีระยะประชิด (Melee attack)
    pub fn melee_attack(&self, time: i32, secondary_attack: bool) -> bool {
        functions::NPC_MeleeAttack(self, time, secondary_attack)
    }

    /// สั่งให้ NPC หยุดโจมตีระยะประชิด
    pub fn stop_melee_attack(&self) -> bool {
        functions::NPC_StopMeleeAttack(self)
    }

    /// ตรวจสอบว่า NPC กำลังโจมตีระยะประชิดอยู่หรือไม่
    #[must_use]
    pub fn is_melee_attacking(&self) -> bool {
        functions::NPC_IsMeleeAttacking(self)
    }

    /// ปรับตั้งสไตล์การต่อสู้ (Fighting Style) ให้กับ NPC
    pub fn set_fighting_style(&self, style: i32) -> bool {
        functions::NPC_SetFightingStyle(self, style)
    }

    /// ดึงรูปแบบสไตล์การต่อสู้ของ NPC
    #[must_use]
    pub fn get_fighting_style(&self) -> i32 {
        functions::NPC_GetFightingStyle(self)
    }

    /// สั่งให้ NPC ยิงปืนตามรายละเอียดที่ระบุ
    pub fn shoot(
        &self,
        weapon: u8,
        hit_id: i32,
        hit_type: i32,
        end_x: f32,
        end_y: f32,
        end_z: f32,
        offset_x: f32,
        offset_y: f32,
        offset_z: f32,
        is_hit: bool,
        check_in_between_flags: u8,
    ) -> bool {
        functions::NPC_Shoot(
            self,
            weapon,
            hit_id,
            hit_type,
            end_x,
            end_y,
            end_z,
            offset_x,
            offset_y,
            offset_z,
            is_hit,
            check_in_between_flags,
        )
    }

    /// ตรวจสอบว่า NPC กำลังกดยิงปืนอยู่หรือไม่
    #[must_use]
    pub fn is_shooting(&self) -> bool {
        functions::NPC_IsShooting(self)
    }

    /// สั่งให้ NPC เล็งเป้าปืนไปยังพิกัดพิกัดที่กำหนด
    pub fn aim_at(
        &self,
        x: f32,
        y: f32,
        z: f32,
        shoot: bool,
        shoot_delay: i32,
        update_angle: bool,
        offset_from_x: f32,
        offset_from_y: f32,
        offset_from_z: f32,
        check_in_between_flags: u8,
    ) -> bool {
        functions::NPC_AimAt(
            self,
            x,
            y,
            z,
            shoot,
            shoot_delay,
            update_angle,
            offset_from_x,
            offset_from_y,
            offset_from_z,
            check_in_between_flags,
        )
    }

    /// สั่งให้ NPC เล็งเป้าปืนไปยังผู้เล่น
    pub fn aim_at_player(
        &self,
        at_player: &Player,
        shoot: bool,
        shoot_delay: i32,
        update_angle: bool,
        offset_x: f32,
        offset_y: f32,
        offset_z: f32,
        offset_from_x: f32,
        offset_from_y: f32,
        offset_from_z: f32,
        check_in_between_flags: u8,
    ) -> bool {
        functions::NPC_AimAtPlayer(
            self,
            at_player,
            shoot,
            shoot_delay,
            update_angle,
            offset_x,
            offset_y,
            offset_z,
            offset_from_x,
            offset_from_y,
            offset_from_z,
            check_in_between_flags,
        )
    }

    /// สั่งให้ NPC เลิกเล็งปืน
    pub fn stop_aim(&self) -> bool {
        functions::NPC_StopAim(self)
    }

    /// ตรวจสอบว่า NPC กำลังอยู่ในโหมดเล็งปืนหรือไม่
    #[must_use]
    pub fn is_aiming(&self) -> bool {
        functions::NPC_IsAiming(self)
    }

    /// ตรวจสอบว่า NPC กำลังเล็งปืนใส่ผู้เล่นคนนี้อยู่หรือไม่
    #[must_use]
    pub fn is_aiming_at_player(&self, at_player: &Player) -> bool {
        functions::NPC_IsAimingAtPlayer(self, at_player)
    }

    /// กำหนดค่าความแม่นยำในการยิงปืน (Weapon Accuracy)
    pub fn set_weapon_accuracy(&self, weapon: i32, accuracy: f32) -> bool {
        functions::NPC_SetWeaponAccuracy(self, weapon, accuracy)
    }

    /// ดึงค่าความแม่นยำในการยิงปืน
    #[must_use]
    pub fn get_weapon_accuracy(&self, weapon: i32) -> f32 {
        functions::NPC_GetWeaponAccuracy(self, weapon)
    }

    /// ตั้งค่าระยะเวลารีโหลดอาวุธในเสี้ยววินาที
    pub fn set_weapon_reload_time(&self, weapon: i32, time: i32) -> bool {
        functions::NPC_SetWeaponReloadTime(self, weapon, time)
    }

    /// ดึงค่าเวลารีโหลดอาวุธ
    #[must_use]
    pub fn get_weapon_reload_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponReloadTime(self, weapon)
    }

    /// ดึงค่าเวลารีโหลดอาวุธตามการปรับตั้งจริง
    #[must_use]
    pub fn get_weapon_actual_reload_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponActualReloadTime(self, weapon)
    }

    /// ตั้งค่าเวลาระหว่างสลับนัดยิงปืน (Shoot Time)
    pub fn set_weapon_shoot_time(&self, weapon: i32, time: i32) -> bool {
        functions::NPC_SetWeaponShootTime(self, weapon, time)
    }

    /// ดึงค่าสลับนัดยิงปืน
    #[must_use]
    pub fn get_weapon_shoot_time(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponShootTime(self, weapon)
    }

    /// ปรับแต่งขนาดความจุแม็กกาซีน
    pub fn set_weapon_clip_size(&self, weapon: i32, size: i32) -> bool {
        functions::NPC_SetWeaponClipSize(self, weapon, size)
    }

    /// ดึงค่าจำกัดขนาดบรรจุแม็กกาซีน
    #[must_use]
    pub fn get_weapon_clip_size(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponClipSize(self, weapon)
    }

    /// ดึงขนาดบรรจุแม็กกาซีนจริง
    #[must_use]
    pub fn get_weapon_actual_clip_size(&self, weapon: i32) -> i32 {
        functions::NPC_GetWeaponActualClipSize(self, weapon)
    }

    /// สั่งให้ NPC เดินทางขึ้นรถ/พาหนะ
    pub fn enter_vehicle(&self, vehicle: &Vehicle, seat_id: i32, move_type: i32) -> bool {
        functions::NPC_EnterVehicle(self, vehicle, seat_id, move_type)
    }

    /// สั่งให้ NPC ลงจากรถ
    pub fn exit_vehicle(&self) -> bool {
        functions::NPC_ExitVehicle(self)
    }

    /// สั่งจับ NPC ยัดลงไปในรถทันที
    pub fn put_in_vehicle(&self, vehicle: &Vehicle, seat_id: i32) -> bool {
        functions::NPC_PutInVehicle(self, vehicle, seat_id)
    }

    /// ดึง NPC ออกจากรถยนต์ทันที
    pub fn remove_from_vehicle(&self) -> bool {
        functions::NPC_RemoveFromVehicle(self)
    }

    /// ดึงโครงสร้างข้อมูลรถยนต์ที่ NPC กำลังใช้งานอยู่
    #[must_use]
    pub fn get_vehicle(&self) -> Option<Vehicle> {
        functions::NPC_GetVehicle(self)
    }

    /// ดึงค่า ID ของรถยนต์ที่ NPC ใช้งาน
    #[must_use]
    pub fn get_vehicle_id(&self) -> i32 {
        functions::NPC_GetVehicleID(self)
    }

    /// ดึงโครงสร้างข้อมูลรถยนต์ที่ NPC กำลังอยู่ในขั้นตอนเคลื่อนตัวขึ้นไป
    #[must_use]
    pub fn get_entering_vehicle(&self) -> Option<Vehicle> {
        functions::NPC_GetEnteringVehicle(self)
    }

    /// ดึงค่า ID ของรถยนต์ที่ NPC กำลังพยายามขึ้น
    #[must_use]
    pub fn get_entering_vehicle_id(&self) -> i32 {
        functions::NPC_GetEnteringVehicleID(self)
    }

    /// ดึงหมายเลขเบาะนั่งในรถยนต์ (Seat ID) ที่ NPC นั่งอยู่
    #[must_use]
    pub fn get_vehicle_seat(&self) -> i32 {
        functions::NPC_GetVehicleSeat(self)
    }

    /// ดึงหมายเลขเบาะนั่งที่ NPC กำลังพยายามนั่ง
    #[must_use]
    pub fn get_entering_vehicle_seat(&self) -> i32 {
        functions::NPC_GetEnteringVehicleSeat(self)
    }

    /// ตรวจสอบว่า NPC กำลังก้าวขึ้นรถหรือไม่
    #[must_use]
    pub fn is_entering_vehicle(&self) -> bool {
        functions::NPC_IsEnteringVehicle(self)
    }

    /// รีเซ็ตท่วงท่าหรือแอนิเมชันของ NPC กลับสู่ค่ามาตรฐาน
    pub fn reset_animation(&self) -> bool {
        functions::NPC_ResetAnimation(self)
    }

    /// สั่งรันแอนิเมชันเฉพาะให้ NPC จาก ID
    pub fn set_animation(
        &self,
        animation_id: i32,
        delta: f32,
        loop_anim: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
    ) -> bool {
        functions::NPC_SetAnimation(
            self,
            animation_id,
            delta,
            loop_anim,
            lock_x,
            lock_y,
            freeze,
            time,
        )
    }

    /// สืบค้นรายละเอียดแอนิเมชันปัจจุบันของ NPC
    pub fn get_animation(
        &self,
        animation_id: &mut i32,
        delta: &mut f32,
        loop_anim: &mut bool,
        lock_x: &mut bool,
        lock_y: &mut bool,
        freeze: &mut bool,
        time: &mut i32,
    ) -> bool {
        functions::NPC_GetAnimation(
            self,
            animation_id,
            delta,
            loop_anim,
            lock_x,
            lock_y,
            freeze,
            time,
        )
    }

    /// โหลดและสั่งใช้งานแอนิเมชันตามชื่อ lib และ animation name
    pub fn apply_animation(
        &self,
        animlib: &str,
        animname: &str,
        delta: f32,
        loop_anim: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
    ) -> bool {
        functions::NPC_ApplyAnimation(
            self, animlib, animname, delta, loop_anim, lock_x, lock_y, freeze, time,
        )
    }

    /// เคลียร์รายการแอนิเมชันที่กำลังเล่นทั้งหมดออกจากตัว NPC
    pub fn clear_animations(&self) -> bool {
        functions::NPC_ClearAnimations(self)
    }

    /// กำหนดท่าทางพิเศษ (Special Action) ให้กับ NPC
    pub fn set_special_action(&self, action: i32) -> bool {
        functions::NPC_SetSpecialAction(self, action)
    }

    /// ดึงค่าท่าทางพิเศษของ NPC
    #[must_use]
    pub fn get_special_action(&self) -> i32 {
        functions::NPC_GetSpecialAction(self)
    }

    /// สั่งรันไฟล์ประวัติการเล่นตัวละคร (.rec) ย้อนหลังให้ NPC เดินตามเส้นทางบันทึก
    pub fn start_playback(
        &self,
        record_name: &str,
        auto_unload: bool,
        start_pos_x: f32,
        start_pos_y: f32,
        start_pos_z: f32,
        start_rot_x: f32,
        start_rot_y: f32,
        start_rot_z: f32,
    ) -> bool {
        functions::NPC_StartPlayback(
            self,
            record_name,
            auto_unload,
            start_pos_x,
            start_pos_y,
            start_pos_z,
            start_rot_x,
            start_rot_y,
            start_rot_z,
        )
    }

    /// สั่งหยุดการเล่นบันทึกย้อนหลัง
    pub fn stop_playback(&self) -> bool {
        functions::NPC_StopPlayback(self)
    }

    /// สั่งหยุดชั่วคราวหรือรันการเล่นบันทึกต่อ
    pub fn pause_playback(&self, paused: bool) -> bool {
        functions::NPC_PausePlayback(self, paused)
    }

    /// ตรวจสอบว่า NPC กำลังเดินตามไฟล์บันทึกย้อนหลังอยู่หรือไม่
    #[must_use]
    pub fn is_playing_playback(&self) -> bool {
        functions::NPC_IsPlayingPlayback(self)
    }

    /// ตรวจสอบว่าไฟล์การบันทึกถูกสั่งหยุดชั่วคราวอยู่หรือไม่
    #[must_use]
    pub fn is_playback_paused(&self) -> bool {
        functions::NPC_IsPlaybackPaused(self)
    }
}
