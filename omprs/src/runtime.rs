pub use omprs_core::{__terminate_event_chain, Runtime, init_async_queue, run_on_main_thread};
use std::sync::OnceLock;

/// รันไทม์ Tokio หลักที่ใช้งานร่วมกับโปรเจกต์
pub static TOKIO_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// แมโครช่วยรันคำสั่ง Async แบบเบื้องหลังและโต้ตอบข้าม Thread
/// ตัวอย่างการใช้งาน:
/// ```
/// run_async!(async move {
///     tokio::time::sleep(Duration::from_secs(1)).await;
///     run_on_main_thread(move || {
///         // do something sync here
///     });
/// });
/// ```
#[macro_export]
macro_rules! run_async {
    ($fut:expr) => {
        if let Some(rt) = omprs::runtime::TOKIO_RT.get() {
            rt.spawn($fut);
        } else {
            log::error!("Tokio runtime is not initialized! Ensure you called `init_async_queue()` and `tokio::runtime::Runtime::new()` in `register!`");
		}
    };
}

/// Registers the gamemode object and it's events
#[macro_export]
macro_rules! register {
    ($name:expr) => {{
		log::info!("Starting register gamemode...");

        // เปิดใช้งานคิวรับข้อมูลจาก Async กลับสู่ Main Thread
        $crate::runtime::init_async_queue();

        // สตาร์ตโกลบอล Tokio Runtime เพื่อรองรับ Async
        omprs::runtime::TOKIO_RT.get_or_init(|| {
            omprs::tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed building Tokio runtime!")
        });

        let obj = std::rc::Rc::new(std::cell::RefCell::new($name));
        omprs::runtime::Runtime.with(|runtime| {
            runtime.borrow_mut().push(obj.clone());
        });
        obj
    }};
}

#[macro_export]
macro_rules! terminate_event {
    ($name:expr) => {
        omp::runtime::__terminate_event_chain.with_borrow_mut(|terminate| {
            *terminate = true;
        });
        return $name
    };
}
