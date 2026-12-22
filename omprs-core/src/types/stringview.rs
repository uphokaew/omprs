//! ออบเจกต์หน้าต่างอ่านข้อมูลและตัวต้านทานการข้ามพื้นที่หน่วยความจำ
//!
//! ชิ้นส่วนสำคัญในการทำ FFI (Foreign Function Interface) กับ C++ ป้องกัน
//! Dangling Pointers และเพิ่มเกราะป้องกันให้กับ String ที่ถูกส่งข้ามภาษา
/// โครงสร้างสำหรับรับข้อมูล String จาก C++ (open.mp)
/// โดยประกอบด้วยขนาดความยาว (`size`) และ raw pointer ไปยังข้อมูลนั้น (`data`)

#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct StringView {
    size: u32,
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
        StringView {
            size: u32::try_from(size).unwrap_or(u32::MAX),
            data,
        }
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
        // SAFETY: `self.data` is checked non-null and `self.size > 0`; caller guarantees validity for `self.size` bytes.
        let slice = unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), self.size as usize) };
        let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.decode(slice);
        cow.into_owned()
    }

    /// ดึงข้อมูล String ในรูปแบบ Cow<'_, str> เพื่อป้องกันการ Allocate ใน Heap หากข้อมูลเป็น ASCII ปกติ
    #[must_use]
    pub fn to_cow(&self) -> std::borrow::Cow<'_, str> {
        if self.data.is_null() || self.size == 0 {
            return std::borrow::Cow::Borrowed("");
        }
        // SAFETY: `self.data` is checked non-null and `self.size > 0`; caller guarantees validity for `self.size` bytes.
        let slice = unsafe { std::slice::from_raw_parts(self.data.cast::<u8>(), self.size as usize) };
        let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.decode(slice);
        cow
    }
}

/// เปลี่ยนฟอร์แมต UTF-8 ใน Rust ให้เป็น Byte Array แบบ Windows-874 พร้อมหาง NUL เพื่อส่งให้ C++
/// หากพบ interior NUL byte จะ log คำเตือนและลบ NUL byte ออกแทนการทิ้งข้อความทั้งหมด
#[must_use]
pub fn encode_to_cstring(text: &str) -> std::ffi::CString {
    let (cow, _encoding_used, _had_errors) = encoding_rs::WINDOWS_874.encode(text);
    let bytes = cow.into_owned();
    match std::ffi::CString::new(bytes) {
        Ok(cstr) => cstr,
        Err(err) => {
            log::warn!(
                "encode_to_cstring encountered interior NUL byte at position {}; stripping NUL bytes",
                err.nul_position()
            );
            let sanitized: Vec<u8> = err.into_vec().into_iter().filter(|&b| b != 0).collect();
            // SAFETY: all interior NUL bytes were filtered out above.
            unsafe { std::ffi::CString::from_vec_unchecked(sanitized) }
        }
    }
}

/// คำเตือน: `StringView` ไม่มี lifetime parameter จึงต้องแน่ใจว่า `&str` ต้นทาง
/// มีอายุยาวกว่าการใช้งาน `StringView` นี้ เพื่อป้องกัน dangling pointer
impl From<&str> for StringView {
    fn from(value: &str) -> Self {
        StringView {
            data: value.as_ptr().cast(),
            size: u32::try_from(value.len()).unwrap_or(u32::MAX),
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

#[cfg(test)]
mod tests {
    use super::{StringBuffer, StringView, encode_to_cstring};

    #[test]
    fn string_buffer_clamps_len_to_capacity() {
        let mut buf = [b'A' as std::ffi::c_char; 4];
        let sb = StringBuffer {
            capacity: 4,
            len: 99,
            data: buf.as_mut_ptr(),
        };
        assert_eq!(sb.get_data(), "AAAA");
    }

    #[test]
    fn string_view_null_and_empty() {
        assert_eq!(StringView::default().get_data(), "");
    }

    #[test]
    fn encode_to_cstring_strips_interior_nul() {
        let cstr = encode_to_cstring("ab\0cd");
        assert_eq!(cstr.to_bytes(), b"abcd");
    }
}
