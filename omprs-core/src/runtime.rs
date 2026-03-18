//! ตัวควบคุมวงจรเวลาและคิวสถานะ (Runtime & Execution)
//!
//! แกนหลักของโปรเจกต์ที่ผูกติด Events ทั้งหมดเอาไว้ด้วยกันผ่าน `RefCell<Vec<OMPRSModule>>`
//! นอกจากนี้ยังใช้รับรองความปลอดภัยในการสับเปลี่ยน State แบบสอดแทรกจากภายนอก
//! ของฝั่ง C++ (API Queue)

use crate::events::Events;
use crossbeam_channel::{Receiver, Sender, unbounded};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use tokio::sync::OnceCell;
use std::sync::OnceLock;

/// รันไทม์ Tokio หลักที่ใช้งานร่วมกับโปรเจกต์
pub static TOKIO_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

type OMPRSModule = Rc<RefCell<dyn Events + 'static>>;
type AsyncCallback = Box<dyn FnOnce() + Send + 'static>;
type AsyncQueueChannels = (Sender<AsyncCallback>, Receiver<AsyncCallback>);

/// คิวเก็บ Closure ฟังก์ชันที่ถูกส่งมาจาก Thread ภายนอก (อาทิ Async Runtime)
pub static ASYNC_QUEUE: OnceCell<AsyncQueueChannels> = OnceCell::const_new();

/// เตรียม Channel `ASYNC_QUEUE` สำหรับใช้งาน
pub fn init_async_queue() {
    if ASYNC_QUEUE.get().is_none() {
        let (tx, rx) = unbounded();
        let _ = ASYNC_QUEUE.set((tx, rx));
    }
}

thread_local! {
    /// Runtime global object that implements all the callbacks and gamemode data
    pub static Runtime: RefCell<Vec<OMPRSModule>> = RefCell::new(Vec::new());
    pub static API_QUEUE: RefCell<Vec<Box<dyn FnOnce()>>> = RefCell::new(Vec::new());
    
    /// LocalSet สำหรับรัน Async Task ภายใน Main Thread
    pub static LOCAL_SET: RefCell<tokio::task::LocalSet> = RefCell::new(tokio::task::LocalSet::new());

    #[doc(hidden)]
    pub static __terminate_event_chain: Cell<bool> = const { Cell::new(false) };
}

pub fn each_module<F>(mut f: F) -> Option<bool>
where
    F: FnMut(&mut dyn Events) -> Option<bool>,
{
    let mut result = None;

    // Clone the Rc map here to drop the borrow immediately, allowing other
    // functions to freely borrow Runtime during event dispatch.
    let modules = Runtime.with(|runtime| runtime.borrow().clone());

    'outer: for module in modules.iter() {
        if let Ok(mut events) = module.try_borrow_mut() {
            result = f(&mut *events);

            if result.is_some() {
                // Check if the event chain should be terminated early.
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
    if let Some(queue) = ASYNC_QUEUE.get() {
        if queue.0.send(Box::new(f)).is_err() {
            log::warn!(
                "run_on_main_thread: failed to queue callback — receiver may have been dropped."
            );
        }
    } else {
        log::warn!(
            "run_on_main_thread: ASYNC_QUEUE is not initialized. Ensure `register!` was called before any async tasks run. Callback dropped."
        );
    }
}
