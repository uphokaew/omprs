//! Dialog style and player response types.

pub mod events;
pub mod functions;
pub use functions::load_functions;

/// Presentation style for an open.mp dialog.
/// <https://www.open.mp/docs/scripting/resources/dialogstyles>
#[repr(i32)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum DialogStyle {
    #[default]
    MsgBox = 0,
    Input,
    List,
    Password,
    TabList,
    TablistHeaders,
}

/// Button pressed by the player when dismissing a dialog.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum DialogResponse {
    /// Right button (typically Cancel / Decline).
    #[default]
    Right = 0,
    /// Left button (typically OK / Accept).
    Left,
}
