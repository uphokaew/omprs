//! Safe wrappers for global and per-player 3D text labels.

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

    /// Creates a global 3D text label at the given world position.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let label = TextLabel::create(
    ///     "Info",
    ///     Colour::from_rgba(0xFFFFFFFF),
    ///     Vector3::new(0.0, 0.0, 4.0),
    ///     25.0,
    ///     0,
    ///     true,
    /// );
    /// ```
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

    /// Destroys a global 3D text label.
    #[must_use]
    pub fn delete(&self) -> bool {
        functions::TextLabel_Destroy(self)
    }

    /// Attaches the 3D text label to a player.
    #[must_use]
    pub fn attach_to_player(&self, player: &Player, offset: Vector3) -> bool {
        functions::TextLabel_AttachToPlayer(self, player, offset.x, offset.y, offset.z)
    }

    /// Attaches the 3D text label to a vehicle.
    #[must_use]
    pub fn attach_to_vehicle(&self, vehicle: &Vehicle, offset: Vector3) -> bool {
        functions::TextLabel_AttachToVehicle(self, vehicle, offset.x, offset.y, offset.z)
    }

    /// Updates the text and colour of the 3D text label.
    #[must_use]
    pub fn update_text(&self, colour: Colour, text: &str) -> bool {
        functions::TextLabel_UpdateText(self, colour.rgba(), text)
    }

    /// Returns `true` if the label is streamed in for `player`.
    #[must_use]
    pub fn is_streamed_in(&self, player: &Player) -> bool {
        functions::TextLabel_IsStreamedIn(player, self)
    }

    /// Returns the label's current text.
    #[must_use]
    pub fn get_text(&self) -> String {
        let mut output = String::new();
        functions::TextLabel_GetText(self, &mut output, 64);
        output
    }

    /// Returns the label's current colour.
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::TextLabel_GetColor(self))
    }

    /// Returns the label's world position.
    #[must_use]
    pub fn get_pos(&self) -> Vector3 {
        let mut out = Vector3::default();
        functions::TextLabel_GetPos(self, &mut out.x, &mut out.y, &mut out.z);
        out
    }

    /// Sets the label's draw distance.
    #[must_use]
    pub fn set_draw_distance(&self, distance: f32) -> bool {
        functions::TextLabel_SetDrawDistance(self, distance)
    }

    /// Returns the label's draw distance.
    #[must_use]
    pub fn get_draw_distance(&self) -> f32 {
        functions::TextLabel_GetDrawDistance(self)
    }

    /// Returns `true` if line-of-sight occlusion checking is enabled.
    #[must_use]
    pub fn get_los(&self) -> bool {
        functions::TextLabel_GetLOS(self)
    }

    /// Enables or disables line-of-sight occlusion checking.
    #[must_use]
    pub fn set_los(&self, status: bool) -> bool {
        functions::TextLabel_SetLOS(self, status)
    }

    /// Returns the label's virtual world.
    #[must_use]
    pub fn get_virtual_world(&self) -> i32 {
        functions::TextLabel_GetVirtualWorld(self)
    }

    /// Sets the label's virtual world.
    #[must_use]
    pub fn set_virtual_world(&self, world: i32) -> bool {
        functions::TextLabel_SetVirtualWorld(self, world)
    }

    /// Returns attachment metadata for this label.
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

    /// Updates the text and colour of this per-player label.
    #[must_use]
    pub fn update_text(&self, colour: Colour, text: &str) -> bool {
        functions::PlayerTextLabel_UpdateText(&self.player, self, colour.rgba(), text)
    }

    /// Returns this per-player label's text.
    #[must_use]
    pub fn get_text(&self) -> String {
        let mut output = String::new();
        functions::PlayerTextLabel_GetText(&self.player, self, &mut output, 64);
        output
    }

    /// Returns this per-player label's colour.
    #[must_use]
    pub fn get_color(&self) -> Colour {
        let mut colourint = 0;
        functions::PlayerTextLabel_GetColor(&self.player, self, &mut colourint);
        Colour::from_rgba(colourint)
    }

    /// Returns this per-player label's position.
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

    /// Returns this per-player label's draw distance.
    #[must_use]
    pub fn get_draw_distance(&self) -> f32 {
        functions::PlayerTextLabel_GetDrawDistance(&self.player, self)
    }

    /// Returns `true` if LOS checking is enabled for this per-player label.
    #[must_use]
    pub fn get_los(&self) -> bool {
        functions::PlayerTextLabel_GetLOS(&self.player, self)
    }

    #[must_use]
    pub fn set_los(&self, status: bool) -> bool {
        functions::PlayerTextLabel_SetLOS(&self.player, self, status)
    }

    /// Returns attachment metadata for this per-player label.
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
