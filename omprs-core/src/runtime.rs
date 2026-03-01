//! ตัวควบคุมวงจรเวลาและคิวสถานะ (Runtime & Execution)
//!
//! แกนหลักของโปรเจกต์ที่ผูกติด Events ทั้งหมดเอาไว้ด้วยกันผ่าน `RefCell<Vec<OMPRSModule>>`
//! นอกจากนี้ยังใช้รับรองความปลอดภัยในการสับเปลี่ยน State แบบสอดแทรกล่วงหน้า
//! ของฝั่ง C++ (API Queue)

use crate::events::Events;
use std::{
    cell::{RefCell, RefMut},
    rc::Rc,
    sync::{Mutex, OnceLock, mpsc},
};

type OMPRSModule = Rc<RefCell<dyn Events + 'static>>;

type AsyncCallback = Box<dyn FnOnce() + Send + 'static>;

type AsyncQueueChannels = (
    Mutex<mpsc::Sender<AsyncCallback>>,
    Mutex<mpsc::Receiver<AsyncCallback>>,
);

/// คิวเก็บ Closure ฟังก์ชันที่ถูกส่งมาจาก Thread ภายนอก (อาทิ Async Runtime)
pub static ASYNC_QUEUE: OnceLock<AsyncQueueChannels> = OnceLock::new();

/// เตรียม Channel `ASYNC_QUEUE` สำหรับใช้งาน
pub fn init_async_queue() {
    ASYNC_QUEUE.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        (Mutex::new(tx), Mutex::new(rx))
    });
}

thread_local! {
    /// Runtime global object that implements all the callbacks and gamemode data
    pub static Runtime: RefCell<Vec<OMPRSModule>> = RefCell::new(Vec::new());

    pub static API_QUEUE: RefCell<Vec<Box<dyn FnOnce()>>> = RefCell::new(Vec::new());

    #[doc(hidden)]
    pub static __terminate_event_chain: RefCell<bool> = const { RefCell::new(false) };
}

pub fn each_module<F>(mut f: F) -> Option<bool>
where
    F: FnMut(RefMut<dyn Events>) -> Option<bool>,
{
    let mut result = None;
    let mut break_iteration = false;

    Runtime.with(|runtime| {
        for module in runtime.borrow().iter() {
            let ret = f(module.borrow_mut());
            result = ret;
            if result.is_none() {
                continue;
            }

            crate::runtime::__terminate_event_chain.with_borrow_mut(|terminate| {
                if *terminate {
                    *terminate = false;
                    break_iteration = true;
                }
            });
            if break_iteration {
                break;
            }
        }
    });

    result
}

pub fn queue_api_call(callback: Box<dyn FnOnce()>) {
    API_QUEUE.with_borrow_mut(|queue| {
        queue.push(callback);
    });
}

/// ส่ง Closure โค้ดที่อาจมี C-FFI หรือไม่ Thread-safe กลับมารันบน Main Thread ขนานกับตัวเกม
pub fn run_on_main_thread<F>(f: F)
where
    F: FnOnce() + Send + 'static,
{
    if let Some(tx) = ASYNC_QUEUE
        .get()
        .and_then(|(tx_lock, _)| tx_lock.lock().ok())
    {
        let _ = tx.send(Box::new(f));
    }
}
