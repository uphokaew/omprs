//! โครงสร้างอาร์เรย์แบบคงที่ (Static Array Allocation)
//!
//! สร้างขึ้นมาเพื่อเป็น Container ข้อมูลขนาดคงที่ (Fixed-size) ลดภาระ Overhead
//! ในการทำ Heap Allocation สามารถเข้าถึงและชี้ข้อมูลได้เร็วขึ้น นิยมใช้ในการชี้
//! สล็อตไอเทมหรือช่องอาวุธของผู้เล่น

use std::ops::{Index, IndexMut};

/// โครงสร้างสำหรับเก็บข้อมูลอาร์เรย์แบบ Static (ตายตัวและไม่เปลี่ยนแปลงขนาด)
/// มักนำมาใช้จัดการส่วนของข้อมูลที่ต้องการประสิทธิภาพสูง โดยอายัดหน่วยความจำขนาดคงที่ (เช่น ช่องอาวุธของผู้เล่น)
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
