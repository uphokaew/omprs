//! Custom model download types (`.dff` / `.txd`) and helpers.

pub mod events;
pub mod functions;
pub use functions::load_functions;
/// Custom model asset type requested by a client.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum ModelDownloadType {
    /// No download.
    #[default]
    NONE = 0,
    /// Geometry model file (`.dff`).
    DFF = 1,
    /// Texture archive file (`.txd`).
    TXD = 2,
}
