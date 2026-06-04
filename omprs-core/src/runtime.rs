//! ตัวควบคุมวงจรเวลาและสถานะแอปพลิเคชัน Bevy (Bevy Runtime & Execution)

use crate::events::Events;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

thread_local! {
    /// ตัวแปรหลักสำหรับเก็บ Bevy App ใน Main Thread
    pub static BEVY_APP: RefCell<Option<bevy_app::App>> = const { RefCell::new(None) };

    /// คิวเก็บ API Call ที่ต้องการดีเฟอร์รันบน Main Thread
    pub static API_QUEUE: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };

    /// ทะเบียนโมดูลปลั๊กอิน (Events Module Registry)
    pub static Runtime: RefCell<Vec<Rc<RefCell<dyn Events + 'static>>>> = RefCell::new(Vec::new());

    #[doc(hidden)]
    pub static __terminate_event_chain: Cell<bool> = const { Cell::new(false) };
}

/// ตัวกำหนดค่าความถี่การอัปเดตของ Bevy App เพื่อความประหยัดทรัพยากร (Throttling)
#[derive(bevy_ecs::prelude::Resource)]
pub struct BevyTickConfig {
    /// ระยะเวลาหน่วงขั้นต่ำในการประมวลผลระบบ Bevy (มิลลิวินาที) เช่น 50ms (20Hz)
    pub throttle_ms: i32,
}

impl BevyTickConfig {
    /// สร้างค่าตั้งค่าความถี่ใหม่ระบุเป็นมิลลิวินาที
    #[must_use]
    pub fn from_millis(ms: i32) -> Self {
        Self { throttle_ms: ms }
    }
}

/// เพิ่มฟังก์ชันเข้าคิวรอรันเพื่อความเข้ากันได้ของ GDK Core
pub fn queue_api_call(callback: Box<dyn FnOnce()>) {
    API_QUEUE.with_borrow_mut(|queue| {
        queue.push(callback);
    });
}

/// ลงทะเบียน Bevy App เข้ากับ Global Runtime
pub fn register_app(app: bevy_app::App) {
    BEVY_APP.with_borrow_mut(|slot| {
        *slot = Some(app);
    });

    // ลงทะเบียน BevyEventDispatcher เป็นดีสแพตเชอร์หลักสำหรับ FFI Callbacks แบบอัตโนมัติ
    Runtime.with(|runtime| {
        let mut rt = runtime.borrow_mut();
        rt.push(Rc::new(RefCell::new(
            crate::bevy::BevyEventDispatcher::new(),
        )));
    });
}

/// รัน Callback ของแต่ละโมดูลที่ลงทะเบียนไว้ตามลำดับ
pub fn each_module<F>(mut f: F) -> Option<bool>
where
    F: FnMut(&mut dyn Events) -> Option<bool>,
{
    let mut result = None;

    // โคลนรายการโมดูลเพื่อหลีกเลี่ยงการกู้ยืมซ้ำซ้อน (Borrow Error) ระหว่างการกระจายเหตุการณ์
    let modules = Runtime.with(|runtime| runtime.borrow().clone());

    'outer: for module in modules.iter() {
        if let Ok(mut events) = module.try_borrow_mut() {
            result = f(&mut *events);

            if result.is_some() {
                // ตรวจสอบว่าต้องการตัดสายลูปทริกเกอร์หรือไม่ (Early Return)
                let should_break = __terminate_event_chain.with(|terminate| {
                    if terminate.get() {
                        terminate.set(false);
                        true
                    } else {
                        false
                    }
                });

                if should_break {
                    break 'outer;
                }
            }
        } else {
            log::warn!(
                "Re-entrancy detected! A module tried to dispatch an event while currently processing one. Execution skipped."
            );
        }
    }
    result
}
