//! Safe wrappers for global and per-player objects.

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

    /// Creates a global object at the given model and coordinates.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let obj = Object::create(1337, Vector3::new(0.0, 0.0, 3.0), Vector3::default(), 300.0);
    /// ```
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

    /// Destroys this global object.
    pub fn destroy(&self) {
        self.defer_api_call(Box::new(move |object| {
            functions::Object_Destroy(&object);
        }));
    }

    /// Attaches this object to a vehicle.
    #[must_use]
    pub fn attach_to_vehicle(&self, vehicle: &Vehicle, offset: Vector3, rotation: Vector3) -> bool {
        functions::Object_AttachToVehicle(
            self, vehicle, offset.x, offset.y, offset.z, rotation.x, rotation.y, rotation.z,
        )
    }

    /// Attaches this object to another global object.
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

    /// Attaches this object to a player.
    #[must_use]
    pub fn attach_to_player(&self, player: &Player, offset: Vector3, rotation: Vector3) -> bool {
        functions::Object_AttachToPlayer(
            self, player, offset.x, offset.y, offset.z, rotation.x, rotation.y, rotation.z,
        )
    }

    /// Sets the object's world position.
    #[must_use]
    pub fn set_pos(&self, position: Vector3) -> bool {
        functions::Object_SetPos(self, position.x, position.y, position.z)
    }

    /// Returns the object's current world position.
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut pos = Vector3::default();
        functions::Object_GetPos(self, &mut pos.x, &mut pos.y, &mut pos.z);
        pos
    }

    /// Sets the object's rotation angles.
    #[must_use]
    pub fn set_rotation(&self, rotation: Vector3) -> bool {
        functions::Object_SetRot(self, rotation.x, rotation.y, rotation.z)
    }

    /// Returns the object's current rotation angles.
    #[must_use]
    pub fn get_rotation(&self) -> Vector3 {
        let mut rotation = Vector3::default();
        functions::Object_GetRot(self, &mut rotation.x, &mut rotation.y, &mut rotation.z);
        rotation
    }

    /// Returns the object's 3D model ID.
    #[must_use]
    pub fn get_model(&self) -> i32 {
        functions::Object_GetModel(self)
    }

    /// Disables camera collision for this object.
    #[must_use]
    pub fn set_no_camera_collision(&self) -> bool {
        functions::Object_SetNoCameraCollision(self)
    }

    /// Smoothly moves the object to the target position and rotation.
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

    /// Stops the object's current movement immediately.
    #[must_use]
    pub fn stop(&self) -> bool {
        functions::Object_Stop(self)
    }

    /// Returns `true` if the object is currently moving.
    #[must_use]
    pub fn is_moving(&self) -> bool {
        functions::Object_IsMoving(self)
    }

    /// Replaces a material slot texture on this object.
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

    /// Renders formatted text onto a material slot of this object.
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

    /// Sets the default camera-collision behaviour for newly created objects.
    #[must_use]
    pub fn set_objects_default_camera_collision(disable: bool) -> bool {
        functions::Object_SetDefaultCameraCollision(disable)
    }

    /// Returns the object's draw distance.
    #[must_use]
    pub fn get_draw_distance(&self) -> f32 {
        functions::Object_GetDrawDistance(self)
    }

    /// Returns the object's current movement speed.
    #[must_use]
    pub fn get_move_speed(&self) -> f32 {
        functions::Object_GetMoveSpeed(self)
    }

    /// Returns the active movement target and speed.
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

    /// Returns attachment metadata for this object.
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

    /// Returns `true` if the specified material slot is in use.
    #[must_use]
    pub fn is_material_slot_used(&self, material_index: i32) -> bool {
        functions::Object_IsMaterialSlotUsed(self, material_index)
    }

    /// Returns material details for the specified slot.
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

    /// Returns `true` if camera collision is disabled for this object.
    #[must_use]
    pub fn is_no_camera_collision(&self) -> bool {
        functions::Object_IsObjectNoCameraCollision(self)
    }

    /// Returns the object's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::Object_GetID(self)
    }

    /// Looks up an object handle by numeric ID.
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

    /// Attaches this per-player object to a vehicle.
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

    /// Attaches this per-player object to another player.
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

    /// Attaches this per-player object to another object.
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

    /// Sets this per-player object's world position.
    #[must_use]
    pub fn set_player_object_pos(&self, position: Vector3) -> bool {
        functions::PlayerObject_SetPos(&self.player, self, position.x, position.y, position.z)
    }

    /// Returns this per-player object's current world position.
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

    /// Sets this per-player object's rotation angles.
    #[must_use]
    pub fn set_player_object_rotation(&self, rotation: Vector3) -> bool {
        functions::PlayerObject_SetRot(&self.player, self, rotation.x, rotation.y, rotation.z)
    }

    /// Returns this per-player object's current rotation angles.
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

    /// Returns this per-player object's model ID.
    #[must_use]
    pub fn get_player_object_model(&self) -> i32 {
        functions::PlayerObject_GetModel(&self.player, self)
    }

    /// Disables camera collision for this per-player object.
    #[must_use]
    pub fn set_player_object_no_camera_collision(&self) -> bool {
        functions::PlayerObject_SetNoCameraCollision(&self.player, self)
    }

    /// Smoothly moves this per-player object to the target position and rotation.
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

    /// Stops this per-player object's movement immediately.
    #[must_use]
    pub fn stop_player_object(&self) -> bool {
        functions::PlayerObject_Stop(&self.player, self)
    }

    /// Returns `true` if this per-player object is currently moving.
    #[must_use]
    pub fn is_player_object_moving(&self) -> bool {
        functions::PlayerObject_IsMoving(&self.player, self)
    }

    /// Replaces a material slot texture on this per-player object.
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

    /// Renders formatted text onto a material slot of this per-player object.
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

    /// Returns this per-player object's draw distance.
    #[must_use]
    pub fn get_player_object_draw_distance(&self) -> f32 {
        functions::PlayerObject_GetDrawDistance(&self.player, self)
    }

    /// Returns this per-player object's current movement speed.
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

    /// Returns attachment metadata for this per-player object.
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

    /// Returns `true` if the specified material slot is in use.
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

    /// Returns `true` if camera collision is disabled.
    #[must_use]
    pub fn is_player_object_no_camera_collision(&self) -> bool {
        functions::PlayerObject_IsNoCameraCollision(&self.player, self)
    }

    /// Returns this per-player object's numeric ID.
    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::PlayerObject_GetID(&self.player, self)
    }
}

/// Target transform and speed for a moving object.
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct ObjectMoveData {
    /// Target world position.
    pub target_pos: Vector3,
    /// Target rotation angles.
    pub target_rot: Vector3,
    /// Movement speed in units per second.
    pub speed: f32,
}

/// Entity type that an object is attached to.
#[repr(C)]
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub enum ObjectAttachmentType {
    #[default]
    None,
    Vehicle,
    Object,
    Player,
}

/// Attachment transform and parent entity metadata.
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct ObjectAttachmentData {
    /// Parent entity type.
    pub attachment_type: ObjectAttachmentType,
    /// Whether to synchronize rotation with the parent entity.
    pub sync_rotation: bool,
    /// Parent entity numeric ID.
    pub ID: i32,
    /// Position offset relative to the parent entity.
    pub offset: Vector3,
    /// Rotation offset relative to the parent entity.
    pub rotation: Vector3,
}

/// Horizontal alignment for object material text.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ObjectMaterialTextAlign {
    Left,
    Center,
    Right,
}

/// Canvas resolution for object material text.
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

/// Material slot type (texture or text).
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ObjectMaterialType {
    None,
    Default,
    Text,
}

/// Extracted properties for an object material slot.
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
