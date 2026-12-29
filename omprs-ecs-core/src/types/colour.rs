//! RGBA/ARGB colour representation and conversion helpers.
//!
//! Bridges the two byte orders used across San Andreas and SA-MP/open.mp:
//! `ARGB` for vehicle paints/attachments and `RGBA` for chat/UI elements.

use std::fmt::Debug;

/// Raw RGBA byte layout (red, green, blue, alpha).
///
#[repr(C)]
#[derive(Default, Copy, Clone, Debug, PartialEq)]
struct Rgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

/// Compact C-ABI union storing colour either as a packed `u32` or byte struct.
///
#[repr(C)]
#[derive(Copy, Clone)]
union ColourData {
    rgba: std::mem::ManuallyDrop<Rgba>,
}

impl Default for ColourData {
    fn default() -> Self {
        ColourData {
            rgba: std::mem::ManuallyDrop::new(Rgba::default()),
        }
    }
}

impl Debug for ColourData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rgba")
            .field("red", unsafe { &self.rgba.r })
            .field("green", unsafe { &self.rgba.g })
            .field("blue", unsafe { &self.rgba.b })
            .field("alpha", unsafe { &self.rgba.a })
            .finish()
    }
}

impl PartialEq for ColourData {
    fn eq(&self, other: &Self) -> bool {
        unsafe { self.rgba == other.rgba }
    }
}

/// Standard open.mp colour value supporting both RGBA and ARGB orderings.
///
/// # Byte Order
/// - `rgba()` / `from_rgba()` — `0xRRGGBBAA` (chat, textdraw, markers).
/// - `argb()` / `from_argb()` — `0xAARRGGBB` (vehicle paint, attachments).
///
/// # Examples
///
/// ```
/// use omprs_ecs_core::types::colour::Colour;
///
/// let red = Colour::from_rgba(0xFF0000FF);
/// assert_eq!(red.rgba(), 0xFF0000FF);
/// assert_eq!(red.argb(), 0xFFFF0000);
/// ```
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    data: ColourData,
}

impl Colour {
    #[must_use]
    pub fn from_rgba(from: u32) -> Colour {
        Colour {
            data: ColourData {
                rgba: std::mem::ManuallyDrop::new(Rgba {
                    r: ((from & 0xFF000000) >> 24) as u8,
                    g: ((from & 0x00FF0000) >> 16) as u8,
                    b: ((from & 0x0000FF00) >> 8) as u8,
                    a: (from & 0x000000FF) as u8,
                }),
            },
        }
    }

    #[must_use]
    pub fn from_argb(from: u32) -> Colour {
        Colour {
            data: ColourData {
                rgba: std::mem::ManuallyDrop::new(Rgba {
                    a: ((from & 0xFF000000) >> 24) as u8,
                    r: ((from & 0x00FF0000) >> 16) as u8,
                    g: ((from & 0x0000FF00) >> 8) as u8,
                    b: (from & 0x000000FF) as u8,
                }),
            },
        }
    }

    #[must_use]
    pub fn rgba(&self) -> u32 {
        unsafe {
            ((u32::from(self.data.rgba.r) << 24) & 0xFF000000)
                | ((u32::from(self.data.rgba.g) << 16) & 0x00FF0000)
                | ((u32::from(self.data.rgba.b) << 8) & 0x0000FF00)
                | (u32::from(self.data.rgba.a) & 0x000000FF)
        }
    }

    #[must_use]
    pub fn argb(&self) -> u32 {
        unsafe {
            ((u32::from(self.data.rgba.a) << 24) & 0xFF000000)
                | ((u32::from(self.data.rgba.r) << 16) & 0x00FF0000)
                | ((u32::from(self.data.rgba.g) << 8) & 0x0000FF00)
                | (u32::from(self.data.rgba.b) & 0x000000FF)
        }
    }

    /// Creates an opaque colour from RGB components (`alpha = 255`).
    #[must_use]
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Colour {
        Colour {
            data: ColourData {
                rgba: std::mem::ManuallyDrop::new(Rgba { r, g, b, a: 255 }),
            },
        }
    }

    /// Creates a colour from individual `(r, g, b, a)` components.
    #[must_use]
    pub fn from_rgba_components(r: u8, g: u8, b: u8, a: u8) -> Colour {
        Colour {
            data: ColourData {
                rgba: std::mem::ManuallyDrop::new(Rgba { r, g, b, a }),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Colour;

    #[test]
    fn colour_rgba_argb_roundtrip() {
        let c = Colour::from_rgba(0x1122_3344);
        assert_eq!(c.rgba(), 0x1122_3344);
        assert_eq!(c.argb(), 0x4411_2233);
        assert_eq!(Colour::from_argb(0x4411_2233), c);
    }

    #[test]
    fn colour_debug_fields_match_channels() {
        let c = Colour::from_rgba_components(10, 20, 30, 40);
        let dbg = format!("{c:?}");
        assert!(dbg.contains("green: 20"));
        assert!(dbg.contains("blue: 30"));
    }
}
