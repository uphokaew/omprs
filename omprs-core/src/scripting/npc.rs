//! NPC Management — เชื่อมต่อ bot เข้าสู่เซิร์ฟเวอร์
//!
//! open.mp C-API เปิดเผยแค่ `NPC_Connect` สำหรับ NPC management
//! ดูข้อมูลอ้างอิง: omp-capi/include/ompcapi.h → struct NPC_t
pub mod events;
pub mod functions;

use std::os::raw::c_void;

pub use functions::load_functions;

/// โครงสร้างข้อมูลสำหรับอ้างอิง NPC handle ภายในเซิร์ฟเวอร์
/// ปัจจุบัน open.mp C-API ไม่ export function ที่รับ NPC handle โดยตรง
/// การสร้าง NPC ทำผ่าน `NPC_Connect` แทน
#[derive(Clone, Copy)]
pub struct NPC {
    handle: *const c_void,
}

impl NPC {
    #[must_use]
    pub fn new(handle: *const c_void) -> Self {
        Self { handle }
    }

    #[must_use]
    pub fn get_handle(&self) -> *const c_void {
        self.handle
    }

    /// เชื่อมต่อ NPC bot เข้าสู่เซิร์ฟเวอร์
    ///
    /// `name` — ชื่อที่จะแสดงใน scoreboard  
    /// `script` — ชื่อ NPC script file (.rec) ที่จะโหลด
    ///
    /// คืนค่า `true` หากเชื่อมต่อสำเร็จ
    #[must_use]
    pub fn connect(name: &str, script: &str) -> bool {
        functions::NPC_Connect(name, script)
    }
}
