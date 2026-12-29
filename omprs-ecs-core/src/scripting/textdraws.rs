//! Safe wrappers for global and per-player textdraws.

use std::ffi::c_void;

pub mod events;
pub mod functions;

use crate::{
    players::Player,
    types::colour::Colour,
    types::vector::{Vector2, Vector3},
};

pub use functions::load_functions;
pub struct TextDraw {
    handle: *const c_void,
}

#[deny(non_snake_case)]
impl TextDraw {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    /// Creates a global `TextDraw` at the given screen position.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// if let Some(td) = TextDraw::create(Vector2::new(320.0, 440.0), "Hello") {
    ///     td.show_for_all();
    /// }
    /// ```
    #[must_use]
    pub fn create(position: Vector2, text: &str) -> Option<TextDraw> {
        let mut _id = -1;
        functions::TextDraw_Create(position.x, position.y, text, &mut _id)
    }

    /// Destroys this global `TextDraw`.
    #[must_use]
    pub fn destroy(&self) -> bool {
        functions::TextDraw_Destroy(self)
    }

    #[must_use]
    pub fn is_shown_for_player(&self, player: &Player) -> bool {
        functions::TextDraw_IsVisibleForPlayer(player, self)
    }

    #[must_use]
    pub fn set_letter_size(&self, size: Vector2) -> bool {
        functions::TextDraw_SetLetterSize(self, size.x, size.y)
    }

    #[must_use]
    pub fn set_text_size(&self, size: Vector2) -> bool {
        functions::TextDraw_SetTextSize(self, size.x, size.y)
    }

    #[must_use]
    pub fn set_alignment(&self, alignment: TextDrawAlignmentTypes) -> bool {
        functions::TextDraw_SetAlignment(self, alignment as i32)
    }

    #[must_use]
    pub fn set_color(&self, colour: Colour) -> bool {
        functions::TextDraw_SetColor(self, colour.rgba())
    }

    /// Enables or disables the background box.
    #[must_use]
    pub fn use_box(&self, use_box: bool) -> bool {
        functions::TextDraw_SetUseBox(self, use_box)
    }

    #[must_use]
    pub fn set_box_color(&self, colour: Colour) -> bool {
        functions::TextDraw_SetBoxColor(self, colour.rgba())
    }

    /// Sets the text drop-shadow size.
    #[must_use]
    pub fn set_shadow(&self, size: i32) -> bool {
        functions::TextDraw_SetShadow(self, size)
    }

    /// Sets the text outline thickness.
    #[must_use]
    pub fn set_outline(&self, size: i32) -> bool {
        functions::TextDraw_SetOutline(self, size)
    }

    #[must_use]
    pub fn set_background_color(&self, colour: Colour) -> bool {
        functions::TextDraw_SetBackgroundColor(self, colour.rgba())
    }

    #[must_use]
    pub fn set_style(&self, font: TextDrawStyle) -> bool {
        functions::TextDraw_SetFont(self, font as i32)
    }

    /// Enables or disables proportional character spacing.
    #[must_use]
    pub fn set_proportional(&self, set: bool) -> bool {
        functions::TextDraw_SetProportional(self, set)
    }

    /// Enables or disables click selection for this textdraw.
    #[must_use]
    pub fn set_selectable(&self, set: bool) -> bool {
        functions::TextDraw_SetSelectable(self, set)
    }

    /// Shows this textdraw to `player`.
    #[must_use]
    pub fn show_for_player(&self, player: &Player) -> bool {
        functions::TextDraw_ShowForPlayer(player, self)
    }

    /// Hides this textdraw from `player`.
    #[must_use]
    pub fn hide_for_player(&self, player: &Player) -> bool {
        functions::TextDraw_HideForPlayer(player, self)
    }

    /// Shows this textdraw to all players.
    #[must_use]
    pub fn show_for_all(&self) -> bool {
        functions::TextDraw_ShowForAll(self)
    }

    /// Hides this textdraw from all players.
    #[must_use]
    pub fn hide_for_all(&self) -> bool {
        functions::TextDraw_HideForAll(self)
    }

    /// Updates the displayed text.
    #[must_use]
    pub fn set_string(&self, text: &str) -> bool {
        functions::TextDraw_SetString(self, text)
    }

    /// Sets the 3D preview model ID.
    #[must_use]
    pub fn set_preview_model(&self, model: i32) -> bool {
        functions::TextDraw_SetPreviewModel(self, model)
    }

    #[must_use]
    pub fn set_preview_rotation(&self, rotation: Vector3, zoom: f32) -> bool {
        functions::TextDraw_SetPreviewRot(self, rotation.x, rotation.y, rotation.z, zoom)
    }

    #[must_use]
    pub fn set_preview_veh_colour(&self, colour1: i32, colour2: i32) -> bool {
        functions::TextDraw_SetPreviewVehCol(self, colour1, colour2)
    }

    /// Sets the screen position of this textdraw.
    #[must_use]
    pub fn set_pos(&self, pos: Vector2) -> bool {
        functions::TextDraw_SetPos(self, pos.x, pos.y)
    }

    /// Returns the current text string.
    #[must_use]
    pub fn get_string(&self) -> String {
        let mut text = String::new();
        functions::TextDraw_GetString(self, &mut text, 16);
        text
    }

    /// Returns the letter width and height.
    #[must_use]
    pub fn get_letter_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::TextDraw_GetLetterSize(self, &mut size.x, &mut size.y);
        size
    }

    /// Returns the bounding text/box dimensions.
    #[must_use]
    pub fn get_text_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::TextDraw_GetTextSize(self, &mut size.x, &mut size.y);
        size
    }

    /// Returns the current screen position.
    #[must_use]
    pub fn get_pos(&self) -> Vector2 {
        let mut pos = Vector2::default();
        functions::TextDraw_GetPos(self, &mut pos.x, &mut pos.y);
        pos
    }

    /// Returns the current text colour.
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::TextDraw_GetColor(self) as u32)
    }

    /// Returns the current background box colour.
    #[must_use]
    pub fn get_box_color(&self) -> Colour {
        Colour::from_rgba(functions::TextDraw_GetBoxColor(self) as u32)
    }

    /// Returns the background/outline colour.
    #[must_use]
    pub fn get_background_color(&self) -> Colour {
        Colour::from_rgba(functions::TextDraw_GetBackgroundColor(self) as u32)
    }

    /// Returns the drop-shadow size.
    #[must_use]
    pub fn get_shadow(&self) -> i32 {
        functions::TextDraw_GetShadow(self)
    }

    /// Returns the outline thickness.
    #[must_use]
    pub fn get_outline(&self) -> i32 {
        functions::TextDraw_GetOutline(self)
    }

    #[must_use]
    pub fn get_style(&self) -> i32 {
        functions::TextDraw_GetFont(self)
    }

    /// Returns `true` if the background box is enabled.
    #[must_use]
    pub fn is_box(&self) -> bool {
        functions::TextDraw_IsBox(self)
    }

    /// Returns `true` if proportional spacing is enabled.
    #[must_use]
    pub fn is_proportional(&self) -> bool {
        functions::TextDraw_IsProportional(self)
    }

    /// Returns `true` if this textdraw is selectable.
    #[must_use]
    pub fn is_selectable(&self) -> bool {
        functions::TextDraw_IsSelectable(self)
    }

    /// Returns the text alignment mode.
    #[must_use]
    pub fn get_alignment(&self) -> TextDrawAlignmentTypes {
        num_traits::FromPrimitive::from_i32(functions::TextDraw_GetAlignment(self))
            .unwrap_or_default()
    }

    /// Returns the 3D preview model ID.
    #[must_use]
    pub fn get_preview_model(&self) -> i32 {
        functions::TextDraw_GetPreviewModel(self)
    }

    #[must_use]
    pub fn get_preview_rotation(&self) -> (Vector3, f32) {
        let mut rotation = Vector3::default();
        let mut zoom = 0.0;
        functions::TextDraw_GetPreviewRot(
            self,
            &mut rotation.x,
            &mut rotation.y,
            &mut rotation.z,
            &mut zoom,
        );
        (rotation, zoom)
    }

    #[must_use]
    pub fn get_preview_veh_colour(&self) -> (i32, i32) {
        let mut colour1 = 0;
        let mut colour2 = 0;
        functions::TextDraw_GetPreviewVehColor(self, &mut colour1, &mut colour2);
        (colour1, colour2)
    }

    /// Updates the displayed text for a specific player.
    #[must_use]
    pub fn set_string_for_player(&self, player: &Player, text: &str) -> bool {
        functions::TextDraw_SetStringForPlayer(self, player, text)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::TextDraw_GetID(self)
    }

    #[must_use]
    pub fn from_id(id: i32) -> Option<TextDraw> {
        functions::TextDraw_FromID(id)
    }
}

pub struct PlayerTextDraw {
    handle: *const c_void,
    pub player: Player,
}

impl PlayerTextDraw {
    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    #[must_use]
    pub fn new(handle: *const c_void, player: Player) -> Self {
        Self { handle, player }
    }

    #[must_use]
    pub fn is_shown(&self) -> bool {
        functions::PlayerTextDraw_IsVisible(&self.player, self)
    }

    #[must_use]
    pub fn set_letter_size(&self, size: Vector2) -> bool {
        functions::PlayerTextDraw_SetLetterSize(&self.player, self, size.x, size.y)
    }

    #[must_use]
    pub fn set_text_size(&self, size: Vector2) -> bool {
        functions::PlayerTextDraw_SetTextSize(&self.player, self, size.x, size.y)
    }

    /// Sets the text alignment for this `PlayerTextDraw`.
    #[must_use]
    pub fn alignment(&self, alignment: TextDrawAlignmentTypes) -> bool {
        functions::PlayerTextDraw_SetAlignment(&self.player, self, alignment as i32)
    }

    /// Sets the text colour for this `PlayerTextDraw`.
    #[must_use]
    pub fn color(&self, colour: Colour) -> bool {
        functions::PlayerTextDraw_SetColor(&self.player, self, colour.rgba())
    }

    /// Enables or disables the background box.
    #[must_use]
    pub fn use_box(&self, box_use: bool) -> bool {
        functions::PlayerTextDraw_UseBox(&self.player, self, box_use)
    }

    #[must_use]
    pub fn set_box_color(&self, colour: Colour) -> bool {
        functions::PlayerTextDraw_SetBoxColor(&self.player, self, colour.rgba())
    }

    /// Sets the text drop-shadow size.
    #[must_use]
    pub fn set_shadow(&self, size: i32) -> bool {
        functions::PlayerTextDraw_SetShadow(&self.player, self, size)
    }

    /// Sets the text outline thickness.
    #[must_use]
    pub fn set_outline(&self, size: i32) -> bool {
        functions::PlayerTextDraw_SetOutline(&self.player, self, size)
    }

    /// Sets the background/outline colour.
    #[must_use]
    pub fn background_color(&self, colour: Colour) -> bool {
        functions::PlayerTextDraw_SetBackgroundColor(&self.player, self, colour.rgba())
    }

    #[must_use]
    pub fn set_style(&self, font: TextDrawStyle) -> bool {
        functions::PlayerTextDraw_SetFont(&self.player, self, font as i32)
    }

    /// Enables or disables proportional character spacing.
    #[must_use]
    pub fn set_proportional(&self, set: bool) -> bool {
        functions::PlayerTextDraw_SetProportional(&self.player, self, set)
    }

    /// Enables or disables click selection.
    #[must_use]
    pub fn set_selectable(&self, set: bool) -> bool {
        functions::PlayerTextDraw_SetSelectable(&self.player, self, set)
    }

    /// Shows this `PlayerTextDraw` to its owning player.
    #[must_use]
    pub fn show(&self) -> bool {
        functions::PlayerTextDraw_Show(&self.player, self)
    }

    /// Hides this `PlayerTextDraw` from its owning player.
    #[must_use]
    pub fn hide(&self) -> bool {
        functions::PlayerTextDraw_Hide(&self.player, self)
    }

    /// Updates the displayed text.
    #[must_use]
    pub fn set_string(&self, text: &str) -> bool {
        functions::PlayerTextDraw_SetString(&self.player, self, text)
    }

    /// Sets the 3D preview model ID.
    #[must_use]
    pub fn set_preview_model(&self, model: i32) -> bool {
        functions::PlayerTextDraw_SetPreviewModel(&self.player, self, model)
    }

    #[must_use]
    pub fn set_preview_rotation(&self, rotation: Vector3, zoom: f32) -> bool {
        functions::PlayerTextDraw_SetPreviewRot(
            &self.player,
            self,
            rotation.x,
            rotation.y,
            rotation.z,
            zoom,
        )
    }

    #[must_use]
    pub fn set_preview_veh_colour(&self, colour1: i32, colour2: i32) -> bool {
        functions::PlayerTextDraw_SetPreviewVehCol(&self.player, self, colour1, colour2)
    }

    /// Sets the screen position.
    #[must_use]
    pub fn set_pos(&self, pos: Vector2) -> bool {
        functions::PlayerTextDraw_SetPos(&self.player, self, pos.x, pos.y)
    }

    /// Returns the current text string.
    #[must_use]
    pub fn get_string(&self) -> String {
        let mut text = String::new();
        functions::PlayerTextDraw_GetString(&self.player, self, &mut text, 16);
        text
    }

    /// Returns the letter width and height.
    #[must_use]
    pub fn get_letter_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::PlayerTextDraw_GetLetterSize(&self.player, self, &mut size.x, &mut size.y);
        size
    }

    /// Returns the bounding text/box dimensions.
    #[must_use]
    pub fn get_text_size(&self) -> Vector2 {
        let mut size = Vector2::default();
        functions::PlayerTextDraw_GetTextSize(&self.player, self, &mut size.x, &mut size.y);
        size
    }

    /// Returns the current screen position.
    #[must_use]
    pub fn get_pos(&self) -> Vector2 {
        let mut pos = Vector2::default();
        functions::PlayerTextDraw_GetPos(&self.player, self, &mut pos.x, &mut pos.y);
        pos
    }

    /// Returns the current text colour.
    #[must_use]
    pub fn get_color(&self) -> Colour {
        Colour::from_rgba(functions::PlayerTextDraw_GetColor(&self.player, self) as u32)
    }

    /// Returns the current background box colour.
    #[must_use]
    pub fn get_box_color(&self) -> Colour {
        Colour::from_rgba(functions::PlayerTextDraw_GetBoxColor(&self.player, self) as u32)
    }

    /// Returns the background/outline colour.
    #[must_use]
    pub fn get_background_colour(&self) -> Colour {
        Colour::from_rgba(functions::PlayerTextDraw_GetBackgroundColor(&self.player, self) as u32)
    }

    /// Returns the drop-shadow size.
    #[must_use]
    pub fn get_shadow(&self) -> i32 {
        functions::PlayerTextDraw_GetShadow(&self.player, self)
    }

    /// Returns the outline thickness.
    #[must_use]
    pub fn get_outline(&self) -> i32 {
        functions::PlayerTextDraw_GetOutline(&self.player, self)
    }

    #[must_use]
    pub fn get_style(&self) -> i32 {
        functions::PlayerTextDraw_GetFont(&self.player, self)
    }

    /// Returns `true` if the background box is enabled.
    #[must_use]
    pub fn is_box(&self) -> bool {
        functions::PlayerTextDraw_IsBox(&self.player, self)
    }

    /// Returns `true` if proportional spacing is enabled.
    #[must_use]
    pub fn is_proportional(&self) -> bool {
        functions::PlayerTextDraw_IsProportional(&self.player, self)
    }

    /// Returns `true` if this textdraw is selectable.
    #[must_use]
    pub fn is_selectable(&self) -> bool {
        functions::PlayerTextDraw_IsSelectable(&self.player, self)
    }

    /// Returns the text alignment mode.
    #[must_use]
    pub fn get_alignment(&self) -> TextDrawAlignmentTypes {
        num_traits::FromPrimitive::from_i32(functions::PlayerTextDraw_GetAlignment(
            &self.player,
            self,
        ))
        .unwrap_or_default()
    }

    /// Returns the 3D preview model ID.
    #[must_use]
    pub fn get_preview_model(&self) -> i32 {
        functions::PlayerTextDraw_GetPreviewModel(&self.player, self)
    }

    #[must_use]
    pub fn get_preview_rotation(&self) -> (Vector3, f32) {
        let mut rotation = Vector3::default();
        let mut zoom = 0.0;
        functions::PlayerTextDraw_GetPreviewRot(
            &self.player,
            self,
            &mut rotation.x,
            &mut rotation.y,
            &mut rotation.z,
            &mut zoom,
        );
        (rotation, zoom)
    }

    #[must_use]
    pub fn get_preview_veh_colour(&self) -> (i32, i32) {
        let mut colour1 = 0;
        let mut colour2 = 0;
        functions::PlayerTextDraw_GetPreviewVehColor(
            &self.player,
            self,
            &mut colour1,
            &mut colour2,
        );
        (colour1, colour2)
    }

    #[must_use]
    pub fn get_id(&self) -> i32 {
        functions::PlayerTextDraw_GetID(&self.player, self)
    }

    #[must_use]
    pub fn from_id(selfid: i32, player: &Player) -> Option<PlayerTextDraw> {
        functions::PlayerTextDraw_FromID(player, selfid)
    }
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, Default, num_derive::FromPrimitive)]
pub enum TextDrawAlignmentTypes {
    #[default]
    Default,
    Left,
    Center,
    Right,
}

#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum TextDrawStyle {
    FontBeckettRegular = 0,
    FontAharoniBold,
    FontBankGothic,
    FontPricedown,
    Sprite,
    Preview,
}
