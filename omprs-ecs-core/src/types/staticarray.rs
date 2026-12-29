//! Fixed-size C-ABI array container.
//!
//! Avoids heap allocation when exchanging fixed-length arrays
//! (such as player weapon slots) across the open.mp C-API.
//!

use std::ops::{Index, IndexMut};

/// Fixed-capacity array wrapper matching the open.mp C-API layout.
///
/// # Examples
///
/// ```
/// use omprs_ecs_core::types::staticarray::StaticArray;
///
/// let mut arr: StaticArray<i32, 3> = StaticArray::default();
/// arr[0] = 42;
/// assert_eq!(arr[0], 42);
/// ```
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct StaticArray<T: Default + Copy, const SIZE: usize> {
    elements: [T; SIZE],
}

impl<T: Default + Copy, const SIZE: usize> Default for StaticArray<T, SIZE> {
    fn default() -> Self {
        Self {
            elements: [T::default(); SIZE],
        }
    }
}

impl<T: Default + Copy, const SIZE: usize> Index<usize> for StaticArray<T, SIZE> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        &self.elements[i]
    }
}

impl<T: Default + Copy, const SIZE: usize> IndexMut<usize> for StaticArray<T, SIZE> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.elements[i]
    }
}

#[cfg(test)]
mod tests {
    use super::StaticArray;

    #[test]
    fn static_array_default_and_indexing() {
        let mut arr: StaticArray<i32, 4> = StaticArray::default();
        assert_eq!(arr[0], 0);
        arr[2] = 42;
        assert_eq!(arr[2], 42);
        assert_eq!(arr[3], 0);
    }
}
