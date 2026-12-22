//! ตัวควบคุมวงจรเวลาและสถานะแอปพลิเคชัน Bevy (Bevy Runtime & Execution)
use crate::events::Events;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    sync::{Mutex, PoisonError},
};

/// จำนวน callback สูงสุดที่ดึงจาก `API_QUEUE` มารันต่อ 1 `OMPRS_OnTick` เพื่อกัน tick กระตุก
pub const DEFAULT_API_QUEUE_BUDGET: usize = 64;

/// คิวเก็บ API Call แบบ thread-safe เพื่อส่งงานจากเธรดอื่นกลับไปรันบน Main Thread ใน `OMPRS_OnTick`
pub static API_QUEUE: Mutex<VecDeque<Box<dyn FnOnce() + Send>>> = Mutex::new(VecDeque::new());

thread_local! {
    /// ตัวแปรหลักสำหรับเก็บ Bevy App (ใช้งานเฉพาะ Main Thread ของ open.mp)
    pub static BEVY_APP: RefCell<Option<bevy_app::App>> = const { RefCell::new(None) };

    /// ทะเบียนโมดูลปลั๊กอิน (Events Module Registry — ใช้งานเฉพาะ Main Thread ของ open.mp)
    pub static Runtime: RefCell<Vec<Rc<RefCell<dyn Events + 'static>>>> = RefCell::new(Vec::new());

    #[doc(hidden)]
    pub static __terminate_event_chain: Cell<bool> = const { Cell::new(false) };
}

/// ตัวกำหนดค่าความถี่การอัปเดตของ Bevy App เพื่อความประหยัดทรัพยากร (Throttling)
/// ระยะเวลาหน่วงขั้นต่ำในการประมวลผลระบบ Bevy (มิลลิวินาที) เช่น 50ms (20Hz)
#[derive(bevy_ecs::prelude::Resource)]
pub struct BevyTickConfig {
    pub throttle_ms: i32,
}

/// สร้างค่าตั้งค่าความถี่ใหม่ระบุเป็นมิลลิวินาที
impl BevyTickConfig {
    #[must_use]
    pub fn from_millis(ms: i32) -> Self {
        Self { throttle_ms: ms }
    }
}

/// เพิ่มฟังก์ชันเข้าคิวเพื่อรันบน Main Thread ของ open.mp ใน `OMPRS_OnTick` ถัดไป
/// เรียกใช้งานได้อย่างปลอดภัยทั้งจาก Main Thread และ Worker Thread
pub fn queue_api_call(callback: Box<dyn FnOnce() + Send>) {
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    queue.push_back(callback);
}

/// เพิ่มฟังก์ชันที่เข้าถึง Bevy ECS `World` เข้าคิวเพื่อรันบน Main Thread ใน `OMPRS_OnTick` ถัดไป
/// ใช้สำหรับส่งผลลัพธ์จาก Worker Thread เข้า Bevy Resource/Event โดยไม่ต้องจับ `BEVY_APP` เอง
pub fn queue_world_call(callback: Box<dyn FnOnce(&mut bevy_ecs::world::World) + Send>) {
    queue_api_call(Box::new(move || {
        BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                callback(app.world_mut());
            } else {
                log::warn!("queue_world_call dropped because BEVY_APP is not registered.");
            }
        });
    }));
}

/// ดึงฟังก์ชันที่รออยู่ใน `API_QUEUE` ออกมาไม่เกิน `max_items` รายการเพื่อรันบน Main Thread
#[doc(hidden)]
pub fn drain_api_queue_limited(max_items: usize) -> Vec<Box<dyn FnOnce() + Send>> {
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    let count = queue.len().min(max_items);
    queue.drain(..count).collect()
}

/// ดึงฟังก์ชันทั้งหมดที่รออยู่ใน `API_QUEUE` ออกมาเพื่อรันบน Main Thread
#[doc(hidden)]
pub fn drain_api_queue() -> Vec<Box<dyn FnOnce() + Send>> {
    let mut queue = API_QUEUE.lock().unwrap_or_else(PoisonError::into_inner);
    queue.drain(..).collect()
}

/// ลงทะเบียน Bevy App เข้ากับ Global Runtime
/// ลงทะเบียน BevyEventDispatcher เป็นดีสแพตเชอร์หลักสำหรับ FFI Callbacks แบบอัตโนมัติ
pub fn register_app(app: bevy_app::App) {
    BEVY_APP.with_borrow_mut(|slot| {
        *slot = Some(app);
    });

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

    let modules = Runtime.with(|runtime| runtime.borrow().clone());

    'outer: for module in modules.iter() {
        if let Ok(mut events) = module.try_borrow_mut() {
            result = f(&mut *events);

            if result.is_some() {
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
