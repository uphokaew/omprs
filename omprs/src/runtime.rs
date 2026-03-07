pub use omprs_core::{__terminate_event_chain, Runtime, init_async_queue, run_on_main_thread};
use std::sync::OnceLock;

/// รันไทม์ Tokio หลักที่ใช้งานร่วมกับโปรเจกต์
pub static TOKIO_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// ฟังก์ชันช่วยรันคำสั่ง Async แบบเบื้องหลัง
/// เป็น Wrapper ควบคุมการทำงานของ Tokio โดยเฉพาะเพื่อความปลอดภัยของบริบท
/// แนะนำให้ใช้คู่กับ `run_on_main` เมื่อต้องการเรียก FFI กลับไปที่ฝั่ง C++
pub fn spawn<F>(fut: F) -> tokio::task::JoinHandle<F::Output>
where
    F: std::future::Future + Send + 'static,
    F::Output: Send + 'static,
{
    if let Some(rt) = crate::runtime::TOKIO_RT.get() {
        rt.spawn(fut)
    } else {
        // Log the error instead of panicking — a panic here would unwind the entire
        // game server process. Spawning an immediately-aborted task is safe and lets
        // callers observe the failure through the JoinHandle if they care.
        log::error!(
            "Tokio runtime is not initialized! Ensure you called `register!` at the start of your gamemode. Task dropped."
        );

        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("failed to build fallback runtime for error reporting");
        let handle = rt.spawn(fut);

        handle.abort();
        rt.shutdown_background(); // release resources immediately, no leak
        handle
    }
}

/// Registers the gamemode object and it's events
///
/// สามารถส่งออบเจกต์ที่ Implement `Events` เข้ามาได้หลายตัวพร้อมกัน
/// ตัวอย่าง: `register!(Gamemode::new(), PlayerEvents::new(), VehicleEvents::new());`
#[macro_export]
macro_rules! register {
    ($($name:expr),+ $(,)?) => {
        {
            log::info!("Starting register gamemode...");

            $crate::runtime::init_async_queue();
            if $crate::runtime::TOKIO_RT.get().is_none() {
                let _ = $crate::runtime::TOKIO_RT.set(
                    tokio::runtime::Builder::new_multi_thread()
                        .enable_all()
                        .build()
                        .expect("Failed building Tokio runtime!")
                );
            }

            $crate::runtime::Runtime.with(|runtime| {
                let mut rt = runtime.borrow_mut();
                $(
                    let obj = std::rc::Rc::new(std::cell::RefCell::new($name));
                    rt.push(obj);
                )+
            });
        }
    };
}

#[macro_export]
macro_rules! terminate_event {
    ($name:expr) => {
        omp::runtime::__terminate_event_chain.with(|terminate| {
            terminate.set(true);
        });
        return $name;
    };
}

/// ส่ง Closure โค้ดที่อาจมี C-FFI หรือไม่ Thread-safe กลับมารันแบบ Sync บน Main Thread
/// ของ SA-MP (CPP) และรอรับค่ากลับแบบ Async อย่างปลอดภัย
/// รับประกันว่าโค้ดที่รันใน Closure นี้จะไม่หลุดไปทำงานค้างใน Background Threads
///
/// คืนค่า `Err(())` หาก main thread หยุดทำงานก่อนที่ผลลัพธ์จะส่งกลับ (เช่น ระหว่าง shutdown)
pub async fn run_on_main<F, R>(f: F) -> Result<R, ()>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel();
    run_on_main_thread(move || {
        let _ = tx.send(f());
    });
    rx.await.map_err(|_| {
        log::warn!("run_on_main: main thread channel dropped (server shutting down?)");
    })
}
