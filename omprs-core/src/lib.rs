//! omprs-core: แกนหลักของไลบรารี (Core Functionality)
//!
//! รวบรวมระบบ FFI ในการโหลดที่อยู่ฟังก์ชัน (Function Address) และมอบ
//! ชนิดข้อมูล (Types), Macro, ตลอดจนการจัดการ Thread แบบปลอดภัยให้ฝั่ง Rust
//! สามารถควบคุมเซิร์ฟเวอร์ open.mp แทน Pawn ได้อย่างเต็มรูปแบบ

#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::missing_transmute_annotations)]

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[macro_use]
mod helper;
pub mod types;

pub mod events;
pub mod scripting;

pub mod runtime;

use std::ffi::c_char;
use std::os::raw::c_void;
use std::sync::OnceLock;

pub use events::Events;
pub use omprs_macros::main;
pub use runtime::{__terminate_event_chain, Runtime, init_async_queue, run_on_main_thread};

pub use scripting::actors;
pub use scripting::checkpoints;
pub use scripting::classes;
pub use scripting::core;
pub use scripting::dialogs;
pub use scripting::gangzones;
pub use scripting::menus;
pub use scripting::models;
pub use scripting::npc;
pub use scripting::objects;
pub use scripting::pickups;
pub use scripting::players;
pub use scripting::textdraws;
pub use scripting::textlabels;
pub use scripting::vehicles;

pub use helper::gen_uid;
pub use smallvec;

#[doc(hidden)]
pub fn init_functions() {
    let address = helper::get_module_symbol_address("$CAPI", "Component_Create")
        .expect("could not find 'Component_Create' address");

    let create_fn: ComponentCreateFn = unsafe { std::mem::transmute(address) };
    let _ = OMPRS_COMPONENT_CREATE.set(create_fn);

    core::load_functions();
    models::load_functions();
    players::load_functions();
    actors::load_functions();
    checkpoints::load_functions();
    classes::load_functions();
    dialogs::load_functions();
    gangzones::load_functions();
    menus::load_functions();
    npc::load_functions();
    objects::load_functions();
    pickups::load_functions();
    textdraws::load_functions();
    textlabels::load_functions();
    vehicles::load_functions();
    events::load_event_functions();
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ComponentVersion {
    pub major: u8,   //< MAJOR version when you make incompatible API changes
    pub minor: u8,   //< MINOR version when you add functionality in a backwards compatible manner
    pub patch: u8,   //< PATCH version when you make backwards compatible bug fixes
    pub prerel: u16, //< PRE-RELEASE version
}

impl ComponentVersion {
    #[must_use]
    pub fn new(major: u8, minor: u8, patch: u8, prerel: u16) -> Self {
        ComponentVersion {
            major,
            minor,
            patch,
            prerel,
        }
    }
}

//ใช้ Type Alias และ OnceLock เพื่อความปลอดภัยและอ่านง่าย
pub type ComponentCreateFn = unsafe extern "C" fn(
    uid: u64,
    name: *const c_char,
    version: ComponentVersion,
    onReady: *const c_void,
    onReset: *const c_void,
    onFree: *const c_void,
) -> *const c_void;

pub static OMPRS_COMPONENT_CREATE: OnceLock<ComponentCreateFn> = OnceLock::new();
