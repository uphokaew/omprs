//! Safe wrapper for open.mp vehicles.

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

    /// Spawns a new vehicle in the world.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let veh = Vehicle::create(411, Vector3::new(0.0, 0.0, 3.0), 0.0, 3, 3, -1, false);
    /// ```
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

    /// Returns the maximum seat count for the given vehicle model.
    #[must_use]
    pub fn get_seats(model_id: i32) -> i32 {
        functions::Vehicle_GetMaxPassengerSeats(model_id)
    }

    /// Destroys this vehicle.
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(|vehicle| {
            functions::Vehicle_Destroy(&vehicle);
        }));
    }

    /// Returns `true` if this vehicle is streamed in for `player`.
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::Vehicle_IsStreamedIn(self, player)
    }

    /// Returns the vehicle's current world position.
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Vehicle_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Sets the vehicle's world position.
    pub fn set_pos(&self, pos: Vector3) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetPos(&vehicle, pos.x, pos.y, pos.z);
        }));
    }

    /// Returns the vehicle's facing angle (yaw) in degrees.
    #[must_use]
    pub fn get_z_angle(&self) -> f32 {
        functions::Vehicle_GetZAngle(self)
    }

    /// Returns the vehicle's rotation quaternion.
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

    /// Returns the distance from this vehicle to the given coordinates.
    #[must_use]
    pub fn get_distance_from_point(&self, pos: Vector3) -> f32 {
        functions::Vehicle_GetDistanceFromPoint(self, pos.x, pos.y, pos.z)
    }

    /// Sets the vehicle's facing angle (yaw) in degrees.
    #[must_use]
    pub fn set_z_angle(&self, angle: f32) -> bool {
        functions::Vehicle_SetZAngle(self, angle)
    }

    /// Sets door lock and objective flags visible to `player`.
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

    /// Respawns this vehicle at its spawn point.
    pub fn set_to_respawn(&self) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetToRespawn(&vehicle);
        }));
    }

    /// Links this vehicle to an interior ID.
    pub fn link_to_interior(&self, interior_id: i32) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_LinkToInterior(&vehicle, interior_id);
        }));
    }

    #[must_use]
    /// Adds a tuning component/mod to this vehicle.
    pub fn add_component(&self, component_id: i32) -> bool {
        functions::Vehicle_AddComponent(self, component_id)
    }

    /// Removes a tuning component/mod from this vehicle.
    #[must_use]
    pub fn remove_component(&self, component_id: i32) -> bool {
        functions::Vehicle_RemoveComponent(self, component_id)
    }

    /// Changes the vehicle's primary and secondary colours.
    #[must_use]
    pub fn change_color(&self, colour1: i32, colour2: i32) -> bool {
        functions::Vehicle_ChangeColor(self, colour1, colour2)
    }

    /// Changes the vehicle's paintjob.
    #[must_use]
    pub fn change_paintjob(&self, paintjob_id: i32) -> bool {
        functions::Vehicle_ChangePaintjob(self, paintjob_id)
    }

    /// Sets the vehicle's health (full `1000.0`, smoking `250.0`).
    pub fn set_health(&self, health: f32) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetHealth(&vehicle, health);
        }));
    }

    /// Returns the vehicle's current health.
    #[must_use]
    pub fn get_health(&self) -> f32 {
        functions::Vehicle_GetHealth(self)
    }

    /// Attaches a trailer to this vehicle.
    #[must_use]
    pub fn attach_trailer(&self, trailer: &Vehicle) -> bool {
        functions::Vehicle_AttachTrailer(self, trailer)
    }

    /// Detaches any trailer currently attached to this vehicle.
    #[must_use]
    pub fn detach_trailer(&self) -> bool {
        functions::Vehicle_DetachTrailer(self)
    }

    /// Returns `true` if a trailer is attached to this vehicle.
    #[must_use]
    pub fn is_trailer_attached(&self) -> bool {
        functions::Vehicle_IsTrailerAttached(self)
    }

    /// Returns the attached trailer handle, if any.
    #[must_use]
    pub fn get_trailer(&self) -> Option<Vehicle> {
        functions::Vehicle_GetTrailer(self)
    }

    /// Sets the licence plate text (takes effect after respawn).
    #[must_use]
    pub fn set_number_plate(&self, number_plate: &str) -> bool {
        functions::Vehicle_SetNumberPlate(self, number_plate)
    }

    /// Returns the vehicle's 3D model ID.
    #[must_use]
    pub fn get_model(&self) -> i32 {
        functions::Vehicle_GetModel(self)
    }

    /// Returns the component ID installed in the given slot.
    #[must_use]
    pub fn get_component_in_slot(&self, slot: i32) -> i32 {
        functions::Vehicle_GetComponentInSlot(self, slot)
    }

    /// Returns the slot category for a component ID.
    #[must_use]
    pub fn get_component_type(component_id: i32) -> i32 {
        functions::Vehicle_GetComponentType(component_id)
    }

    /// Returns `true` if the component ID is compatible with the vehicle model.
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

    /// Fully repairs the vehicle including visual damage and windows.
    pub fn repair(&self) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_Repair(&vehicle);
        }));
    }

    /// Returns the vehicle's linear velocity vector.
    #[must_use]
    pub fn get_velocity(&self) -> Vector3 {
        let mut velocity = Vector3::default();
        functions::Vehicle_GetVelocity(self, &mut velocity.x, &mut velocity.y, &mut velocity.z);
        velocity
    }

    /// Sets the vehicle's linear velocity vector.
    pub fn set_velocity(&self, velocity: Vector3) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_SetVelocity(&vehicle, velocity.x, velocity.y, velocity.z);
        }));
    }

    /// Sets the vehicle's angular velocity vector.
    #[must_use]
    pub fn set_angular_velocity(&self, velocity: Vector3) -> bool {
        functions::Vehicle_SetAngularVelocity(self, velocity.x, velocity.y, velocity.z)
    }

    /// Returns the vehicle's visual damage bitmasks.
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

    /// Updates the vehicle's visual damage bitmasks (panels, doors, lights, tyres).
    pub fn update_damage_status(&self, panels: i32, doors: i32, lights: i32, tires: i32) {
        self.defer_api_call(Box::new(move |vehicle| {
            functions::Vehicle_UpdateDamageStatus(&vehicle, panels, doors, lights, tires);
        }));
    }

    /// Returns model dimension/offset metadata for the given vehicle model.
    #[must_use]
    pub fn get_model_info(model: i32, infotype: i32) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Vehicle_GetModelInfo(model, infotype, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Sets the vehicle's virtual world.
    #[must_use]
    pub fn set_virtual_world(&self, virtual_world: i32) -> bool {
        functions::Vehicle_SetVirtualWorld(self, virtual_world)
    }

    /// Returns the vehicle's current virtual world.
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::Vehicle_GetVirtualWorld(self)
    }

    /// Returns the aircraft landing gear state.
    #[must_use]
    pub fn get_landing_gear_state(&self) -> i32 {
        functions::Vehicle_GetLandingGearState(self)
    }

    /// Creates a static pre-loaded vehicle.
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

    /// Enables or disables friendly fire for this vehicle.
    #[must_use]
    pub fn enable_friendly_fire() -> bool {
        functions::Vehicle_EnableFriendlyFire()
    }

    /// Returns the vehicle's initial spawn data.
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

    /// Updates the vehicle's spawn transform, model, colours, respawn delay, and interior.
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

    /// Counts active vehicles using the given model ID.
    #[must_use]
    pub fn get_model_count(model_id: i32) -> i32 {
        functions::Vehicle_GetModelCount(model_id)
    }

    /// Returns the number of distinct vehicle models in use.
    #[must_use]
    pub fn get_models_used() -> i32 {
        functions::Vehicle_GetModelsUsed()
    }

    /// Returns the vehicle's current paintjob ID.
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

    /// Returns the vehicle's current interior ID.
    #[must_use]
    pub fn get_interior(&self) -> i32 {
        functions::Vehicle_GetInterior(self)
    }

    /// Returns the vehicle's licence plate text.
    #[must_use]
    pub fn get_number_plate(&self) -> String {
        let mut number_plate = String::new();
        functions::Vehicle_GetNumberPlate(self, &mut number_plate, 16);
        number_plate
    }

    /// Sets the unoccupied respawn delay in seconds.
    #[must_use]
    pub fn set_respawn_delay(&self, respawn_delay: i32) -> bool {
        functions::Vehicle_SetRespawnDelay(self, respawn_delay)
    }

    /// Returns the unoccupied respawn delay in seconds.
    #[must_use]
    pub fn get_respawn_delay(&self) -> i32 {
        functions::Vehicle_GetRespawnDelay(self)
    }

    /// Returns the towing cab vehicle handle for this trailer.
    #[must_use]
    pub fn get_cab(&self) -> Option<Vehicle> {
        functions::Vehicle_GetCab(self)
    }

    /// Returns the last tick when this vehicle was occupied.
    #[must_use]
    pub fn get_occupied_tick(&self) -> i32 {
        functions::Vehicle_GetOccupiedTick(self)
    }

    /// Returns the last tick when this vehicle respawned.
    #[must_use]
    pub fn get_respawn_tick(&self) -> i32 {
        functions::Vehicle_GetRespawnTick(self)
    }

    /// Returns `true` if this vehicle has been driven since spawn.
    #[must_use]
    pub fn has_been_occupied(&self) -> bool {
        functions::Vehicle_HasBeenOccupied(self)
    }

    /// Returns `true` if this vehicle is currently occupied.
    #[must_use]
    pub fn is_occupied(&self) -> bool {
        functions::Vehicle_IsOccupied(self)
    }

    /// Returns `true` if this vehicle has been marked dead.
    #[must_use]
    pub fn is_dead(&self) -> bool {
        functions::Vehicle_IsDead(self)
    }

    /// Enables or disables the vehicle siren.
    #[must_use]
    pub fn toggle_siren_enabled(&self, status: bool) -> bool {
        functions::Vehicle_ToggleSirenEnabled(self, status)
    }

    /// Returns `true` if the siren is currently enabled.
    #[must_use]
    pub fn is_siren_enabled(&self) -> bool {
        functions::Vehicle_IsSirenEnabled(self)
    }

    /// Returns the last player who drove this vehicle.
    #[must_use]
    pub fn get_last_driver(&self) -> Option<Player> {
        functions::Vehicle_GetLastDriver(self)
    }

    /// Returns the player currently driving this vehicle.
    #[must_use]
    pub fn get_driver(&self) -> Option<Player> {
        functions::Vehicle_GetDriver(self)
    }

    /// Returns the raw siren state.
    #[must_use]
    pub fn get_siren_state(&self) -> i32 {
        functions::Vehicle_GetParamsSirenState(self)
    }

    /// Returns the Hydra thruster angle.
    #[must_use]
    pub fn get_hydra_reactor_angle(&self) -> u32 {
        functions::Vehicle_GetHydraReactorAngle(self)
    }

    /// Returns the train's current speed.
    #[must_use]
    pub fn get_train_speed(&self) -> f32 {
        functions::Vehicle_GetTrainSpeed(self)
    }

    /// Returns the vehicle's 3x3 orientation basis matrix.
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
