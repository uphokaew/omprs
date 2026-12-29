//! C-ABI string view/buffer wrappers and Windows-874 encoding helpers.
//!
//! Guards against null pointers and out-of-bounds reads when exchanging
//! strings with open.mp C++ APIs.
/// Non-owning string view passed to or received from open.mp.
/// Stores a byte length (`size`) and raw pointer (`data`).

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

    /// Decodes the referenced bytes into an owned Rust `String`.
    /// Checks for null pointers and slices strictly within `size` bytes to avoid
    /// out-of-bounds reads; decodes non-ASCII bytes as Windows-874 (Thai).
    ///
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

    /// Decodes the referenced bytes into a `Cow<'_, str>`, avoiding allocation for ASCII.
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

/// Encodes a Rust `&str` as a NUL-terminated Windows-874 `CString`.
/// Logs a warning and strips interior NUL bytes instead of dropping the string.
///
/// # Examples
///
/// ```
/// let c = omprs_ecs_core::types::stringview::encode_to_cstring("hello\0world");
/// assert_eq!(c.to_bytes(), b"helloworld");
/// ```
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

/// Warning: `StringView` carries no lifetime parameter; callers must ensure
/// the source `&str` outlives the returned `StringView`.
impl From<&str> for StringView {
    fn from(value: &str) -> Self {
        StringView {
            data: value.as_ptr().cast(),
            size: u32::try_from(value.len()).unwrap_or(u32::MAX),
        }
    }
}

/// Output string buffer matching open.mp's `CAPIStringBuffer`.
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct StringBuffer {
    pub capacity: u32,
    pub len: u32,
    pub data: *mut std::ffi::c_char,
}

impl StringBuffer {
    /// Decodes the referenced bytes into an owned Rust `String`.
    ///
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
