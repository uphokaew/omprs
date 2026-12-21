pub mod events;
pub mod functions;

use crate::{
    players::Player,
    runtime::queue_api_call,
    types::vector::{Vector3, Vector4},
};

pub use functions::load_functions;

use std::ffi::c_void;

pub struct Vehicle {
    handle: *const c_void,
}

impl Vehicle {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// สร้างยานพาหนะ (Vehicle) ขึ้นมาในโลกเกม
    #[must_use]
    pub fn create(
        model_id: i32,
        pos: Vector3,
        rotation: f32,
        colour1: i32,
        colour2: i32,
        respawn_delay: i32,
        add_siren: bool,
    ) -> Option<Vehicle> {
        let mut _id = 0;
        functions::Vehicle_Create(
            model_id,
            pos.x,
            pos.y,
            pos.z,
            rotation,
            colour1,
            colour2,
            respawn_delay,
            add_siren,
            &mut _id,
        )
    }

    /// ตรวจสอบจำนวนที่นั่งสูงสุดของยานพาหนะรุ่นนั้น
    #[must_use]
    pub fn get_seats(model_id: i32) -> i32 {
        functions::Vehicle_GetMaxPassengerSeats(model_id)
    }

    /// ทำลายและลบยานพาหนะคันนี้ทิ้ง
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(|vehicle| {
            functions::Vehicle_Destroy(&vehicle);
        }));
    }

    /// ตรวจสอบว่ายานพาหนะคันนี้ถูกโหลดขึ้นมาบนหน้าจอของผู้เล่นเป้าหมายหรือยัง
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::Vehicle_IsStreamedIn(self, player)
    }

    /// ค้นหาพิกัดโลกของรถคันนี้
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Vehicle_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// กำหนดตำแหน่งพิกัดใหม่ให้รถคันนี้
    pub fn set_pos(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetPos(&vehicle, pos.x, pos.y, pos.z);
        }));
    }

    /// ดึงองศาการหันหน้าของรถบนแกน Z (Yaw)
    #[must_use]
    pub fn get_z_angle(&self) -> f32 {
        functions::Vehicle_GetZAngle(self)
    }

    /// ดึงค่าการหมุนของรถบนทุกแกน (Quaternion)
    #[must_use]
    pub fn get_rotation_quat(&self) -> Vector4 {
        let mut rotation = Vector4::default();
        functions::Vehicle_GetRotationQuat(
            self,
            &mut rotation.w,
            &mut rotation.x,
            &mut rotation.y,
            &mut rotation.z,
        );
        rotation
    }

    /// ใช้คำนวณระยะห่างระหว่างรถคันนี้กับพิกัดที่ระบุ
    #[must_use]
    pub fn get_distance_from_point(&self, pos: Vector3) -> f32 {
        functions::Vehicle_GetDistanceFromPoint(self, pos.x, pos.y, pos.z)
    }

    /// ตั้งค่ามุมหันหน้า (Z Angle) ให้กับรถคันนี้
    #[must_use]
    pub fn set_z_angle(&self, angle: f32) -> bool {
        functions::Vehicle_SetZAngle(self, angle)
    }

    /// ตั้งค่าสถานะประตูหรือจุดประสงค์ (Objective) ให้ปรากฏพิเศษเฉพาะผู้เล่นเป้าหมาย
    #[must_use]
    pub fn set_params_for_player(&self, player: &Player, params: VehicleParams) -> bool {
        functions::Vehicle_SetParamsForPlayer(
            self,
            player,
            i32::from(params.objective),
            i32::from(params.doors),
        )
    }

    #[must_use]
    pub fn use_manual_engine_and_lights() -> bool {
        functions::Vehicle_UseManualEngineAndLights()
    }

    #[must_use]
    pub fn set_params(&self, params: VehicleParams) -> bool {
        functions::Vehicle_SetParamsEx(
            self,
            i32::from(params.engine),
            i32::from(params.lights),
            i32::from(params.alarm),
            i32::from(params.doors),
            i32::from(params.bonnet),
            i32::from(params.boot),
            i32::from(params.objective),
        )
    }

    #[must_use]
    pub fn get_params(&self) -> VehicleParams {
        let mut params = VehicleParams::default();
        functions::Vehicle_GetParamsEx(
            self,
            &mut params.engine,
            &mut params.lights,
            &mut params.alarm,
            &mut params.doors,
            &mut params.bonnet,
            &mut params.boot,
            &mut params.objective,
        );
        params
    }

    /// สั่งรถคันนี้หลุดตายและกลับไปเกิดใหม่ ณ จุดตั้งต้น
    pub fn set_to_respawn(&self) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetToRespawn(&vehicle);
        }));
    }

    /// โอนย้ายรถเข้าสู่โลกภายในอาคาร (Interior)
    pub fn link_to_interior(&self, interior_id: i32) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_LinkToInterior(&vehicle, interior_id);
        }));
    }

    #[must_use]
    /// ติดตั้งชิ้นส่วนแต่งรถ (Component/Mod) ให้กับรถคันนี้
    pub fn add_component(&self, component_id: i32) -> bool {
        functions::Vehicle_AddComponent(self, component_id)
    }

    /// ถอดชิ้นส่วนแต่งรถออก
    #[must_use]
    pub fn remove_component(&self, component_id: i32) -> bool {
        functions::Vehicle_RemoveComponent(self, component_id)
    }

    /// เปลี่ยนสีหลักและสีรองของยานพาหนะ
    #[must_use]
    pub fn change_color(&self, colour1: i32, colour2: i32) -> bool {
        functions::Vehicle_ChangeColor(self, colour1, colour2)
    }

    /// เปลี่ยนลายสติ๊กเกอร์ (Paintjob) ของรถ
    #[must_use]
    pub fn change_paintjob(&self, paintjob_id: i32) -> bool {
        functions::Vehicle_ChangePaintjob(self, paintjob_id)
    }

    /// ตั้งค่าเลือด (สภาพเครื่องยนต์) ของรถ (เต็ม 1000.0, ควันขึ้น 250.0)
    pub fn set_health(&self, health: f32) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetHealth(&vehicle, health);
        }));
    }

    /// ดึงสถานะเลือดของรถคันปัจจุบัน
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::Vehicle_GetHealth(self)
    }

    /// เอายานพาหนะนี้ไปผูกติดกับรถอีกคันในฐานะพ่วง (Trailer)
    #[must_use]
    pub fn attach_trailer(&self, trailer: &Vehicle) -> bool {
        functions::Vehicle_AttachTrailer(self, trailer)
    }

    /// ปลดพ่วงที่กำลังเชื่อมต่อหรือลากรถคันนี้อยู่ออก
    #[must_use]
    pub fn detach_trailer(&self) -> bool {
        functions::Vehicle_DetachTrailer(self)
    }

    /// ตรวจสอบว่ารถคันนี้มีพ่วงพ่วงท้ายอยู่หรือไม่
    #[must_use]
    pub fn is_trailer_attached(&self) -> bool {
        functions::Vehicle_IsTrailerAttached(self)
    }

    /// ดึงไอดีของส่วนพ่วงที่ต่ออยู่กับรถคันนี้
    #[must_use]
    pub fn get_trailer(&self) -> Option<Vehicle> {
        functions::Vehicle_GetTrailer(self)
    }

    /// เปลี่ยนป้ายทะเบียนรถคันนี้ (ต้องรีสปอว์นเพื่อให้เห็นผล)
    #[must_use]
    pub fn set_number_plate(&self, number_plate: &str) -> bool {
        functions::Vehicle_SetNumberPlate(self, number_plate)
    }

    /// ดึงหมายเลขโมเดล 3 มิติของยานพาหนะ
    #[must_use]
    pub fn get_model(&self) -> i32 {
        functions::Vehicle_GetModel(self)
    }

    /// ตรวจสอบประเภทช่องสล็อตไอเท็มแต่งรถ (Mod Component Slot) ของรถคันนี้
    #[must_use]
    pub fn get_component_in_slot(&self, slot: i32) -> i32 {
        functions::Vehicle_GetComponentInSlot(self, slot)
    }

    /// ค้นหาประเภทของชิ้นส่วนแต่งรถจากไอดี
    #[must_use]
    pub fn get_component_type(component_id: i32) -> i32 {
        functions::Vehicle_GetComponentType(component_id)
    }

    /// ตรวจสอบว่าโมเดลรถรุ่นนี้ สามารถใส่ชิ้นส่วนแต่ง (Component) เลขนี้ได้หรือไม่
    #[must_use]
    pub fn can_have_component(model_id: i32, component_id: i32) -> bool {
        functions::Vehicle_CanHaveComponent(model_id, component_id)
    }

    #[must_use]
    pub fn get_random_car_col_pair(model_id: i32) -> (i32, i32, i32, i32) {
        let (mut colour1, mut colour2, mut colour3, mut colour4) = Default::default();
        functions::Vehicle_GetRandomColorPair(
            model_id,
            &mut colour1,
            &mut colour2,
            &mut colour3,
            &mut colour4,
        );
        (colour1, colour2, colour3, colour4)
    }

    #[must_use]
    pub fn colour_index_to_colour(colour_index: i32, alpha: i32) -> i32 {
        functions::Vehicle_ColorIndexToColor(colour_index, alpha)
    }

    /// ซ่อมยานพาหนะให้กลับมาสมบูรณ์แบบ 100% (รวมถึงซ่อมกระจกและรอยบุบ)
    pub fn repair(&self) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_Repair(&vehicle);
        }));
    }

    /// ดึงแรงลอยตัวและความเร็วของยานพาหนะ (Velocity) บนทุกแกน
    #[must_use]
    pub fn get_velocity(&self) -> Vector3 {
        let mut velocity = Vector3::default();
        functions::Vehicle_GetVelocity(self, &mut velocity.x, &mut velocity.y, &mut velocity.z);
        velocity
    }

    /// สั่งผลักดันหรือเพิ่มความเร็วเคลื่อนที่ให้รถบนแกน X, Y, Z
    pub fn set_velocity(&self, velocity: Vector3) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetVelocity(&vehicle, velocity.x, velocity.y, velocity.z);
        }));
    }

    /// กำหนดค่าการหมุนเหวี่ยงและความเร็วตามมุมต่างๆ ของยานพาหนะ
    #[must_use]
    pub fn set_angular_velocity(&self, velocity: Vector3) -> bool {
        functions::Vehicle_SetAngularVelocity(self, velocity.x, velocity.y, velocity.z)
    }

    /// ดึงสถานะความเสียหายต่างๆ เช่น ประตู กระจก ยางแตก
    #[must_use]
    pub fn get_damage_status(&self) -> VehicleDamageStatusData {
        let (mut panels, mut doors, mut lights, mut tires) = Default::default();
        functions::Vehicle_GetDamageStatus(self, &mut panels, &mut doors, &mut lights, &mut tires);
        VehicleDamageStatusData {
            panels,
            doors,
            lights,
            tires,
        }
    }

    /// ควบคุมชิ้นส่วนความเสียหายจำลอง เช่น ทำให้ยางแตก หรือกระจกแตกทันที
    pub fn update_damage_status(&self, panels: i32, doors: i32, lights: i32, tires: i32) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_UpdateDamageStatus(&vehicle, panels, doors, lights, tires);
        }));
    }

    /// ดึงลักษณะขนาดสัดส่วนหรือพิกัดของเบาะที่นั่งตามรุ่นยานพาหนะ
    #[must_use]
    pub fn get_model_info(model: i32, infotype: i32) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Vehicle_GetModelInfo(model, infotype, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// กำหนดโอนย้ายรถนี้ไปยัง Virtual World หมายเลขที่ต้องการ
    #[must_use]
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::Vehicle_SetVirtualWorld(self, virtual_world)
    }

    /// ดึงหมายเลข Virtual World หน้าปัจจุบันที่รถคันนี้อาศัยอยู่
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Vehicle_GetVirtualWorld(self)
    }

    /// ตรวจสอบสถานะการกางหรือเก็บล้อของเครื่องบิน (Landing Gear)
    #[must_use]
    pub fn get_landing_gear_state(&self) -> i32 {
        functions::Vehicle_GetLandingGearState(self)
    }

    /// สร้างรถแบบกึ่งถาวรที่โมเดลจะโหลดล่วงหน้า (Pre-loaded) เหมาะสำหรับเซิร์ฟเวอร์หลัก
    #[must_use]
    pub fn create_static(
        model_id: i32,
        spawn: Vector3,
        angle: f32,
        colour1: i32,
        colour2: i32,
        respawn_delay: i32,
        add_siren: bool,
    ) -> Option<Vehicle> {
        let mut _id = 0;
        functions::Vehicle_AddStaticEx(
            model_id,
            spawn.x,
            spawn.y,
            spawn.z,
            angle,
            colour1,
            colour2,
            respawn_delay,
            add_siren,
            &mut _id,
        )
    }

    /// อนุญาตให้รถชนกันในทีมเดียวกันได้ (Friendly Fire)
    #[must_use]
    pub fn enable_friendly_fire() -> bool {
        functions::Vehicle_EnableFriendlyFire()
    }

    /// ดึงข้อมูลจุดตั้งต้น สี และการตั้งค่าพื้นฐานของรถตอนที่เกิดครั้งแรก
    #[must_use]
    pub fn get_spawn_info(&self) -> VehicleSpawnData {
        let (
            mut position,
            mut rotation,
            mut colour1,
            mut colour2,
            respawn_delay,
            model_id,
            siren,
            interior,
        ): (Vector3, f32, i32, i32, i32, i32, bool, i32) = Default::default();
        functions::Vehicle_GetSpawnInfo(
            self,
            &mut position.x,
            &mut position.y,
            &mut position.z,
            &mut rotation,
            &mut colour1,
            &mut colour2,
        );

        VehicleSpawnData {
            respawn_delay,
            model_id,
            position,
            rotation,
            colour1,
            colour2,
            siren,
            interior,
        }
    }

    /// ปรับแต่งตำแหน่งจุดเกิด, โมเดล, สี, ดีเลย์การเกิดใหม่, และโลกภายในอาคารสำหรับยานพาหนะคันนี้
    #[must_use]
    pub fn set_spawn_info(&self, data: VehicleSpawnData) -> bool {
        functions::Vehicle_SetSpawnInfo(
            self,
            data.model_id,
            data.position.x,
            data.position.y,
            data.position.z,
            data.rotation,
            data.colour1,
            data.colour2,
            data.respawn_delay,
            data.interior,
        )
    }

    /// นับจำนวนรถที่เป็นโมเดล 3 มิติรุ่นเดียวกันในเซิร์ฟเวอร์
    #[must_use]
    pub fn get_model_count(model_id: i32) -> i32 {
        functions::Vehicle_GetModelCount(model_id)
    }

    /// ดึงจำนวนประเภทรถ (Models) ต่างๆ ที่โหลดขึ้นมาใช้งานบนเซิร์ฟเวอร์
    #[must_use]
    pub fn get_models_used() -> i32 {
        functions::Vehicle_GetModelsUsed()
    }

    /// ดึงหมายเลขแพ็กเกจลวดลายแต่งรถ (Paintjob) ปัจจุบัน
    #[must_use]
    pub fn get_paintjob(&self) -> i32 {
        functions::Vehicle_GetPaintjob(self)
    }

    #[must_use]
    pub fn get_color(&self) -> (i32, i32) {
        let mut colour1 = -1;
        let mut colour2 = -1;
        functions::Vehicle_GetColor(self, &mut colour1, &mut colour2);
        (colour1, colour2)
    }

    /// ดึงโลกภายในอาคาร (Interior) ปัจจุบันที่รถคันนี้จอดอยู่
    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::Vehicle_GetInterior(self)
    }

    /// ดึงข้อมูลป้ายทะเบียนรถปัจจุบัน
    #[must_use]
    pub fn get_number_plate(&self) -> String {
        let mut number_plate = String::new();
        functions::Vehicle_GetNumberPlate(self, &mut number_plate, 16);
        number_plate
    }

    /// ตั้งเวลา (เป็นวินาที) ให้รถเกิดใหม่เองหากไม่มีใครขับ
    #[must_use]
    pub fn set_respawn_delay(&self, respawn_delay: i32) -> bool {
        functions::Vehicle_SetRespawnDelay(self, respawn_delay)
    }

    /// ดูค่าเวลาดีเลย์การเกิดใหม่ของรถคันนี้
    #[must_use]
    pub fn get_respawn_delay(&self) -> i32 {
        functions::Vehicle_GetRespawnDelay(self)
    }

    /// ดึงไอดีของรถบรรทุกลากจูง (Cab) หน้าเครื่องยนตร์พ่วงนี้
    #[must_use]
    pub fn get_cab(&self) -> Option<Vehicle> {
        functions::Vehicle_GetCab(self)
    }

    /// ดึงค่าเวลา (Tick) ล่าสุดที่รถถูกขับ
    #[must_use]
    pub fn get_occupied_tick(&self) -> i32 {
        functions::Vehicle_GetOccupiedTick(self)
    }

    /// ดึงค่าเวลา (Tick) ล่าสุดเมื่อตอนที่รถเกิดใหม่
    #[must_use]
    pub fn get_respawn_tick(&self) -> i32 {
        functions::Vehicle_GetRespawnTick(self)
    }

    /// ตรวจสอบว่าเคยมีผู้เล่นเข้าครอบครองหรือขับขี่รถคันนี้มาก่อนหรือไม่
    #[must_use]
    pub fn has_been_occupied(&self) -> bool {
        functions::Vehicle_HasBeenOccupied(self)
    }

    /// ตรวจสอบว่ารถคันนี้กำลังถูกเข้าขับขี่อยู่ใช่หรือไม่
    #[must_use]
    pub fn is_occupied(&self) -> bool {
        functions::Vehicle_IsOccupied(self)
    }

    /// ตรวจสอบว่าเครื่องยนต์กลไกของรถคันนี้พังยับเยินแล้วหรือยัง
    #[must_use]
    pub fn is_dead(&self) -> bool {
        functions::Vehicle_IsDead(self)
    }

    /// สลับเปิด-ปิดเสียงไซเรนของรถตำรวจ/พยาบาล/ดับเพลิง
    #[must_use]
    pub fn toggle_siren_enabled(&self, status: bool) -> bool {
        functions::Vehicle_ToggleSirenEnabled(self, status)
    }

    /// อ่านตรวจสอบว่าไซเรนของรถคันนี้เปิดดังอยู่หรือไม่
    #[must_use]
    pub fn is_siren_enabled(&self) -> bool {
        functions::Vehicle_IsSirenEnabled(self)
    }

    /// สืบค้นออบเจกต์ผู้เล่นที่ขึ้นขับขี่รถคันนี้เป็นชื่อล่าสุด
    #[must_use]
    pub fn get_last_driver(&self) -> Option<Player> {
        functions::Vehicle_GetLastDriver(self)
    }

    /// สืบค้นหาผู้เล่นที่เป็นคนควบคุมคนขับ ณ วินาทีนี้
    #[must_use]
    pub fn get_driver(&self) -> Option<Player> {
        functions::Vehicle_GetDriver(self)
    }

    /// ดูสถานะไฟไซเรนของยานพาหนะเฉพาะรูปแบบ (Siren State)
    #[must_use]
    pub fn get_siren_state(&self) -> i32 {
        functions::Vehicle_GetParamsSirenState(self)
    }

    /// ดึงมุมทิศทางการบิดตัวของเครื่องพ่นไอพ่นของเครื่องบิน Hydra
    #[must_use]
    pub fn get_hydra_reactor_angle(&self) -> u32 {
        functions::Vehicle_GetHydraReactorAngle(self)
    }

    /// ดึงความเร็ววิ่งสับรางของรถไฟ
    #[must_use]
    pub fn get_train_speed(&self) -> f32 {
        functions::Vehicle_GetTrainSpeed(self)
    }

    /// ส่งคืนความซับซ้อนของพื้นที่ 3 มิติ (Right, Up, At) สำหรับประมวลผลมุมกล้องหรือฟิสิกส์
    #[must_use]
    pub fn get_matrix(&self) -> VehicleMatrix {
        let (mut right, mut up, mut at): (Vector3, Vector3, Vector3) = Default::default();
        functions::Vehicle_GetMatrix(
            self,
            &mut right.x,
            &mut right.y,
            &mut right.z,
            &mut up.x,
            &mut up.y,
            &mut up.z,
            &mut at.x,
            &mut at.y,
            &mut at.z,
        );
        VehicleMatrix { right, up, at }
    }

    #[must_use]
    pub fn get_occupant(&self, seat: i32) -> Option<Player> {
        functions::Vehicle_GetOccupant(self, seat)
    }

    #[must_use]
    pub fn get_max_passengers(model: i32) -> i32 {
        functions::Vehicle_GetMaxPassengerSeats(model)
    }

    #[must_use]
    pub fn count_occupants(&self) -> i32 {
        functions::Vehicle_CountOccupants(self)
    }

    #[must_use]
    pub fn get_from_id(id: i32) -> Option<Vehicle> {
        functions::Vehicle_FromID(id)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Vehicle_GetID(self)
    }

    fn defer_api_call(&self, callback: Box<dyn FnOnce(Self) + Send>) {
        let vehicle_id = self.get_id();
        queue_api_call(Box::new(move || {
            let vehicle = if let Some(vehicle) = Self::get_from_id(vehicle_id) {
                vehicle
            } else {
                log::error!("vehicle with id={vehicle_id} not found");
                return;
            };
            callback(vehicle);
        }));
    }
}

#[repr(C)]
pub struct VehicleParams {
    pub engine: i8,
    pub lights: i8,
    pub alarm: i8,
    pub doors: i8,
    pub bonnet: i8,
    pub boot: i8,
    pub objective: i8,
    pub siren: i8,
    pub door_driver: i8,
    pub door_passenger: i8,
    pub door_back_left: i8,
    pub door_back_right: i8,
    pub window_driver: i8,
    pub window_passenger: i8,
    pub window_back_left: i8,
    pub window_back_right: i8,
}

impl Default for VehicleParams {
    fn default() -> Self {
        Self {
            engine: -1,
            lights: -1,
            alarm: -1,
            doors: -1,
            bonnet: -1,
            boot: -1,
            objective: -1,
            siren: -1,
            door_driver: -1,
            door_passenger: -1,
            door_back_left: -1,
            door_back_right: -1,
            window_driver: -1,
            window_passenger: -1,
            window_back_left: -1,
            window_back_right: -1,
        }
    }
}

#[repr(C)]
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct UnoccupiedVehicleUpdate {
    pub seat: i32,
    pub position: Vector3,
    pub velocity: Vector3,
}

#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct VehicleDamageStatusData {
    pub panels: i32,
    pub doors: i32,
    pub lights: i32,
    pub tires: i32,
}

#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct VehicleSpawnData {
    pub respawn_delay: i32,
    pub model_id: i32,
    pub position: Vector3,
    pub rotation: f32,
    pub colour1: i32,
    pub colour2: i32,
    pub siren: bool,
    pub interior: i32,
}

#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct VehicleMatrix {
    pub right: Vector3,
    pub up: Vector3,
    pub at: Vector3,
}
