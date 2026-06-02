//! ตัวควบคุมวงจรเวลาและสถานะแอปพลิเคชัน Bevy (Bevy Runtime & Execution)

use crate::events::Events;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use std::sync::{Mutex, OnceLock};
use std::sync::mpsc::{channel, Sender, Receiver};

type DeferredCall = Box<dyn FnOnce() + Send + 'static>;

static API_SENDER: OnceLock<Sender<DeferredCall>> = OnceLock::new();
static API_RECEIVER: OnceLock<Mutex<Receiver<DeferredCall>>> = OnceLock::new();

thread_local! {
    /// ตัวแปรหลักสำหรับเก็บ Bevy App ใน Main Thread
    pub static BEVY_APP: RefCell<Option<bevy_app::App>> = const { RefCell::new(None) };

    /// คิวเก็บ API Call ที่ต้องการดีเฟอร์รันบน Main Thread (เฉพาะเธรดหลักเท่านั้น เพื่อความเข้ากันได้)
    pub static API_QUEUE: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };

    /// ทะเบียนโมดูลปลั๊กอิน (Events Module Registry)
    pub static Runtime: RefCell<Vec<Rc<RefCell<dyn Events + 'static>>>> = RefCell::new(Vec::new());

    #[doc(hidden)]
    pub static __terminate_event_chain: Cell<bool> = const { Cell::new(false) };
}

/// ส่งฟังก์ชันมาประมวลผลบนเธรดหลัก (Main Thread) อย่างปลอดภัยข้ามเธรด
pub fn execute_on_main(callback: DeferredCall) {
    let tx = API_SENDER.get_or_init(|| {
        let (tx, rx) = channel();
        let _ = API_RECEIVER.set(Mutex::new(rx));
        tx
    });
    let _ = tx.send(callback);
}

/// เพิ่มฟังก์ชันเข้าคิวรอรันเพื่อความเข้ากันได้ของ GDK Core (รันเฉพาะใน Main Thread)
pub fn queue_api_call(callback: Box<dyn FnOnce()>) {
    API_QUEUE.with_borrow_mut(|queue| {
        queue.push(callback);
    });
}

/// ดึงคิวของฟังก์ชันทั้งหมด (ทั้งจากเธรดหลักและเธรดเบื้องหลัง) และนำมารันบน Main Thread
///
/// # Safety
/// ฟังก์ชันนี้ควรเรียกใช้งานบน Main Thread เท่านั้น
pub unsafe fn drain_api_queue() {
    // 1. เคลียร์คิวประมวลผลฝั่ง Thread-local (เดิม)
    let local_calls = API_QUEUE.with_borrow_mut(|q| std::mem::take(q));
    for callback in local_calls {
        callback();
    }

    // 2. เคลียร์คิวประมวลผลฝั่ง Global (ข้ามเธรด)
    if let Some(rx_lock) = API_RECEIVER.get() {
        if let Ok(rx) = rx_lock.lock() {
            while let Ok(callback) = rx.try_recv() {
                callback();
            }
        }
    }
}

/// มาโครช่วยรันตรรกะบน Main Thread จากเธรดเบื้องหลังอย่างรวดเร็วและกระชับ
#[macro_export]
macro_rules! execute_on_main {
    ($($body:tt)*) => {
        $crate::runtime::execute_on_main(Box::new(move || {
            $($body)*
        }));
    };
}

/// ลงทะเบียน Bevy App เข้ากับ Global Runtime
pub fn register_app(app: bevy_app::App) {
    BEVY_APP.with_borrow_mut(|slot| {
        *slot = Some(app);
    });

    // ลงทะเบียน BevyEventDispatcher เป็นดีสแพตเชอร์หลักสำหรับ FFI Callbacks แบบอัตโนมัติ
    Runtime.with(|runtime| {
        let mut rt = runtime.borrow_mut();
        rt.push(Rc::new(RefCell::new(crate::bevy::BevyEventDispatcher::new())));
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




