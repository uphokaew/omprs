//! C-ABI 2D, 3D, and 4D math vector types.
//!
//! Implements standard arithmetic operators (`+`, `-`, `*`, `/`) for
//! screen positions, world coordinates, velocities, and quaternions.
//!

use std::ops::{Add, Div, Mul, Sub};

/// Two-dimensional vector (`x`, `y`).
/// Commonly used for 2D screen, UI, or map coordinates.
///
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    #[must_use]
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn length(self) -> f32 {
        ((self.x * self.x) + (self.y * self.y)).sqrt()
    }
}

impl Add for Vector2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Vector2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vector2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Vector2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul for Vector2 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Vector2 {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl Div for Vector2 {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Vector2 {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}

/// Three-dimensional vector (`x`, `y`, `z`).
/// Primary coordinate type for world positions and velocities in open.mp.
///
/// # Examples
///
/// ```
/// use omprs_ecs_core::types::vector::Vector3;
///
/// let v = Vector3::new(3.0, 4.0, 0.0);
/// assert_eq!(v.length(), 5.0);
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    #[must_use]
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[must_use]
    pub fn length(self) -> f32 {
        ((self.x * self.x) + (self.y * self.y) + (self.z * self.z)).sqrt()
    }
}

impl Add for Vector3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Vector3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub for Vector3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Mul for Vector3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Vector3 {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}

impl Div for Vector3 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Vector3 {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
            z: self.z / rhs.z,
        }
    }
}

/// Four-dimensional vector (`x`, `y`, `z`, `w`).
/// Commonly used for quaternion rotations.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vector4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vector4 {
    #[must_use]
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    #[must_use]
    pub fn length(self) -> f32 {
        ((self.x * self.x) + (self.y * self.y) + (self.z * self.z) + (self.w * self.w)).sqrt()
    }
}

impl Add for Vector4 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Vector4 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
            w: self.w + rhs.w,
        }
    }
}

impl Sub for Vector4 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector4 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
            w: self.w - rhs.w,
        }
    }
}

impl Mul for Vector4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Vector4 {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
            w: self.w * rhs.w,
        }
    }
}

impl Div for Vector4 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Vector4 {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
            z: self.z / rhs.z,
            w: self.w / rhs.w,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Vector2, Vector3, Vector4};

    #[test]
    fn vector2_arithmetic_and_length() {
        let a = Vector2::new(3.0, 4.0);
        let b = Vector2::new(1.0, 2.0);
        assert_eq!(a + b, Vector2::new(4.0, 6.0));
        assert_eq!(a - b, Vector2::new(2.0, 2.0));
        assert_eq!(a * b, Vector2::new(3.0, 8.0));
        assert_eq!(a / b, Vector2::new(3.0, 2.0));
        assert!((a.length() - 5.0).abs() < 1e-6);
    }

    #[test]
    fn vector3_arithmetic_and_length() {
        let a = Vector3::new(1.0, 2.0, 2.0);
        let b = Vector3::new(2.0, 4.0, 2.0);
        assert_eq!(a + b, Vector3::new(3.0, 6.0, 4.0));
        assert_eq!(b - a, Vector3::new(1.0, 2.0, 0.0));
        assert!((a.length() - 3.0).abs() < 1e-6);
    }

    #[test]
    fn vector4_arithmetic_and_length() {
        let a = Vector4::new(2.0, 0.0, 0.0, 0.0);
        let b = Vector4::new(1.0, 2.0, 3.0, 4.0);
        assert_eq!(a + b, Vector4::new(3.0, 2.0, 3.0, 4.0));
        assert!((a.length() - 2.0).abs() < 1e-6);
    }
}
