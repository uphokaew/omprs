//! ชุดฟังก์ชันช่วยเหลือและการโหลดไลบรารีแบบไดนามิก (Helper & Linker)
//!
//! โมดูลเบื้องหลังที่รวมตัวโหลดสัญลักษณ์ฟังก์ชันข้าม OS ทั้ง Windows (`GetProcAddress`)
//! และ Linux (`dlsym`) ทำให้ก้าวข้ามขีดจำกัดด้าน FFI โดยอัตโนมัติ พร้อม Macro
//! สำหรับจัดการ Boilerplate

#[cfg(target_os = "windows")]
use windows::{
    Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
    core::{PCSTR, PCWSTR},
};

#[cfg(target_os = "linux")]
use std::os::raw;

#[cfg(target_os = "linux")]
#[link(name = "dl")]
unsafe extern "C" {
    fn dlsym(handle: *mut raw::c_void, symbol: *const raw::c_char) -> *mut raw::c_void;
}

/// มาโคร `load_function!` มีหน้าที่ **ดึงฟังก์ชันจากเซิร์ฟเวอร์ (C-API) มาให้ Rust ใช้งาน**
///
/// **นำไปใช้กับอะไร?**
/// - ใช้สำหรับ Native Functions หรือฟังก์ชันคำสั่งดั้งเดิมของ SA-MP/open.mp เช่น `GivePlayerWeapon`, `SetPlayerPos`, `CreateVehicle`
/// - *ไม่ใช่* สำหรับการสร้าง Event/Callback (อันนั้นจะเป็นหน้าที่ของ `add_handler!`)
///
/// **ขั้นตอนการทำงาน:**
/// 1. แปลงชื่อฟังก์ชัน (`$name`) เช่น `GivePlayerWeapon` ให้เป็นข้อความสตริง
/// 2. วิ่งไปค้นหาที่อยู่ (Memory Address) ของความสามารถนี้จากตัวประมวลผลเซิร์ฟเวอร์หลัก (ผ่าน `get_module_symbol_address`)
/// 3. เก็บ Pointer ที่เจ้านั้นมาใส่ไว้ในกล่องตัวแปร (เช่น `unsafe { OMPRS_GivePlayerWeapon }`) ให้ฝั่ง Rust หยิบไปเรียกใช้งานได้ตลอด
///
/// **ทำไมถึงส่งค่า `"$CAPI"` ไปแต่ไม่ได้ใช้บน Linux?**
/// บน Linux โค้ดภายใน `get_module_symbol_address` ตัดพารามิเตอร์ `_module` ทิ้งแล้วใช้ `std::ptr::null_mut()`
/// โยนเข้า `dlsym` แทน ซึ่งในทางระบบปฏิบัติการ Linux การใช้ NULL handle (เปรียบเสมือน `RTLD_DEFAULT`)
/// หมายถึงคำสั่งให้ "ค้นหาสัญลักษณ์ (Symbol) นี้จากไลบรารีทั้งหมดใน Process ปัจจุบันโดยอัตโนมัติ"
/// จึงสามารถดึงที่อยู่ของ open.mp C-API ออกมาได้โดยไม่ต้องระบุชื่อเป้าหมายอย่างตายตัว
macro_rules! load_function {
    ($name:expr) => {
        paste::paste! {
            let prefixed = stringify!($name);
            // ใช้ if let แทน .expect เพื่อรองรับ optional functions
            // ฟังก์ชันที่ไม่พบจะยังคงเป็น None — native! wrapper จัดการ None
            // ด้วย graceful return (Default::default()) อยู่แล้ว
            if let Some(address) = crate::helper::get_module_symbol_address("$CAPI", &prefixed) {
                #[allow(non_upper_case_globals)]
                unsafe {
                    [<OMPRS_$name>] = Some(std::mem::transmute(address));
                }
            } else {
                log::warn!(
                    "Function '{}' not found in server API — calls will be no-ops. \
                     (This is normal for optional component functions.)",
                    prefixed
                );
            }
        }
    };
}

#[cfg(target_os = "windows")]
pub fn get_module_symbol_address(module: &str, symbol: &str) -> Option<usize> {
    use std::{ffi::CString, iter};

    let module = module
        .encode_utf16()
        .chain(iter::once(0))
        .collect::<Vec<u16>>();
    let symbol = CString::new(symbol).unwrap();

    unsafe {
        let handle = GetModuleHandleW(PCWSTR(module.as_ptr() as _)).unwrap();
        GetProcAddress(handle, PCSTR(symbol.as_ptr() as _)).map(|func| func as usize)
    }
}

#[cfg(target_os = "linux")]
pub fn get_module_symbol_address(_module: &str, symbol: &str) -> Option<usize> {
    use std::ffi::CString;
    let symbol = CString::new(symbol).unwrap();

    // dlsym returns NULL when the symbol is not found.
    // Wrapping NULL as Some(0) would cause silent UB when the pointer is called.
    let ptr = unsafe { dlsym(std::ptr::null_mut(), symbol.as_ptr()) };
    if ptr.is_null() {
        None
    } else {
        Some(ptr as usize)
    }
}

/// มาโคร `add_handler!` มีหน้าที่ **ส่งฟังก์ชันของเราไปลงทะเบียนกับเซิร์ฟเวอร์ (Event Callbacks)**
///
/// **นำไปใช้กับอะไร?**
/// - ใช้เฉพาะกับเหตุการณ์ (Events) ที่เกิดขึ้นในเกม เพื่อให้เซิร์ฟเวอร์ทักมาหา Rust เช่น `onPlayerConnect`, `onPlayerText`, `onVehicleDeath`
/// - *ไม่ใช่* สำหรับการสั่งการเซิร์ฟเวอร์ให้ทำงาน (อันนั้นคือ `load_function!` ถือสิทธิรับคำสั่ง)
///
/// **ขั้นตอนการทำงาน:**
/// - `OMPRS_Event_AddHandler` เป็น C-API Function Pointer ที่เปรียบเสมือน "พนักงานรับเรื่อง" ของเซิร์ฟเวอร์ open.mp (ซึ่งถูกโหลดหัวมาก่อนผ่าน `load_event_functions()`)
/// - มาโครนี้จะเรียกพนักงานเพื่อส่งชื่อ Event (แบบ `CString`) ไปบอกตัวเซิร์ฟเวอร์หลัก
/// - จากนั้นส่ง Pointer ของตัวฟังก์ชันฝั่ง Rust ของเราเข้าไป (เช่น `OMPRS_OnPlayerConnect` ซึ่งเป็น Callback แจ้งเตือนคนเข้าเซิร์ฟ)
/// - เซิร์ฟเวอร์จะจดจำฟังก์ชันตัวนี้ไว้ และเมื่อมีผู้เล่นเชื่อมต่อเข้าเกม มันจะหันกลับมาเรียก (Trigger) โค้ดใน Rust ตรงจังหวะพอดี
macro_rules! add_handler {
    ($name:expr) => {
        paste::paste! {
            let cstring = std::ffi::CString::new(stringify!($name)).unwrap();
            // Use OnceLock getter — safe, no static mut access
            if let Some(func) = crate::events::OMPRS_Event_AddHandler.get() {
                func(
                    cstring.as_ptr(),
                    0,
                    [<OMPRS_$name:camel>] as *const std::ffi::c_void,
                );
            } else {
                log::error!("Event_AddHandler not initialized when registering '{}'", stringify!($name));
            }
        }
    };
}

#[must_use]
pub fn gen_uid() -> u64 {
    // XOR both halves so we don't throw away the lower 64 bits,
    // giving us full 64-bit entropy from the UUID v4 random bits.
    let (hi, lo) = uuid::Uuid::new_v4().as_u64_pair();
    hi ^ lo
}
