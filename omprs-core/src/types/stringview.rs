//! ออบเจกต์หน้าต่างอ่านข้อมูลและตัวต้านทานการข้ามพื้นที่หน่วยความจำ
//!
//! ชิ้นส่วนสำคัญในการทำ FFI (Foreign Function Interface) กับ C++ ป้องกัน
//! Dangling Pointers และเพิ่มเกราะป้องกันให้กับ String ที่ถูกส่งข้ามภาษา
/// โครงสร้างสำหรับรับข้อมูล String จาก C++ (open.mp)
/// โดยประกอบด้วยขนาดความยาว (`size`) และ raw pointer ไปยังข้อมูลนั้น (`data`)

#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct StringView {
    size: usize,
    data: *const std::ffi::c_char,
}

impl Default for StringView {
    fn default() -> Self {
        Self::new(std::ptr::null(), 0)
    }
}

impl StringView {
    #[must_use]
    pub fn new(data: *const std::ffi::c_char, size: usize) -> Self {
        StringView { size, data }
    }

    /// ดึงข้อมูล String ออกมาจาก Raw Pointer อย่างปลอดภัย (Safe Data Extraction)
    /// มีการตรวจสอบ Pointer ว่าเป็น Null หรือไม่ และใช้ความยาว (`size`) ในการสร้าง Slice
    /// เพื่อหลีกเลี่ยงข้อผิดพลาดแบบ Out-Of-Bounds Read พร้อมกับป้องกันโปรแกรมเด้งเมื่อเจอตัวอักษรที่ไม่ใช่ UTF-8 (ด้วย `from_utf8_lossy`)
    /// แยกวิเคราะห์ข้อมูล Byte กลับเป็น UTF-8 (ซัพพอร์ตภาษาไทย Windows-874)
    #[must_use]
    pub fn get_data(&self) -> String {
        if self.data.is_null() || self.size == 0 {
            return String::new();
        }
        let slice = unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), self.size) };
        let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.decode(slice);
        cow.into_owned()
    }

    /// ดึงข้อมูล String ในรูปแบบ Cow<'_, str> เพื่อป้องกันการ Allocate ใน Heap หากข้อมูลเป็น ASCII ปกติ
    #[must_use]
    pub fn to_cow(&self) -> std::borrow::Cow<'_, str> {
        if self.data.is_null() || self.size == 0 {
            return std::borrow::Cow::Borrowed("");
        }
        let slice = unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), self.size) };
        let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.decode(slice);
        cow
    }
}

/// เปลี่ยนฟอร์แมต UTF-8 ใน Rust ให้เป็น Byte Array แบบ Windows-874 พร้อมหาง NUL เพื่อส่งให้ C++
#[must_use]
pub fn encode_to_cstring(text: &str) -> std::ffi::CString {
    let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.encode(text);
    std::ffi::CString::new(cow.into_owned()).unwrap_or_default()
}

impl From<&str> for StringView {
    fn from(value: &str) -> Self {
        StringView {
            data: value.as_ptr().cast(),
            size: value.len(),
        }
    }
}

/// โครงสร้างสำหรับส่ง Buffer ให้ C++ เขียนข้อมูลกลับมา (open.mp CAPIStringBuffer)
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct StringBuffer {
    pub capacity: u32,
    pub len: u32,
    pub data: *mut std::ffi::c_char,
}

impl StringBuffer {
    /// ดึงข้อมูล String ออกมาจาก Raw Pointer อย่างปลอดภัย (Safe Data Extraction)
    /// แยกวิเคราะห์ข้อมูล Byte กลับเป็น UTF-8 (ซัพพอร์ตภาษาไทย Windows-874)
    #[must_use]
    pub fn get_data(&self) -> String {
        if self.data.is_null() || self.len == 0 {
            return String::new();
        }
        let safe_len = self.len.min(self.capacity) as usize;
        // SAFETY: `self.data` is checked non-null and `safe_len` is clamped to `self.capacity`.
        let slice = unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), safe_len) };
        let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.decode(slice);
        cow.into_owned()
    }
}
