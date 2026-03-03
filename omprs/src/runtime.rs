pub use omprs_core::{__terminate_event_chain, Runtime, init_async_queue, run_on_main_thread};
use std::sync::OnceLock;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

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
        if let Some(rt) = $crate::runtime::TOKIO_RT.get() {
            rt.spawn($fut);
        } else {
            log::error!("Tokio runtime is not initialized! Ensure you called `init_async_queue()` and `tokio::runtime::Runtime::new()` in `register!`");
		}
    };
}

/// Registers the gamemode object and it's events
///
/// สามารถส่งออบเจกต์ที่ Implement `Events` เข้ามาได้หลายตัวพร้อมกัน
/// ตัวอย่าง: `register!(Gamemode::new(), PlayerEvents::new(), VehicleEvents::new());`
#[macro_export]
macro_rules! register {
    ($($name:expr),+ $(,)?) => {{
        log::info!("Starting register gamemode...");

        // เปิดใช้งานคิวรับข้อมูลจาก Async กลับสู่ Main Thread
        $crate::runtime::init_async_queue();

        // สตาร์ตโกลบอล Tokio Runtime เพื่อรองรับ Async
        $crate::runtime::TOKIO_RT.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed building Tokio runtime!")
        });

        // ดึงตัวละคร/วัตถุของแต่ละ Event แล้วเก็บเข้า Global Runtime Queue ตามลำดับ
        $crate::runtime::Runtime.with(|runtime| {
            let mut rt = runtime.borrow_mut();
            $(
                let obj = std::rc::Rc::new(std::cell::RefCell::new($name));
                rt.push(obj);
            )+
        });

        // Usually, the return value of register! is only kept alive, so simply returning `()` is fine,
        // as the actual references are held inside the static thread local `Runtime`.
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

/// `Promise` สำหรับใช้สื่อสารและดึงข้อมูลจาก Main Thread กลับมายัง Async Runtime
/// โดยจำลองการทำงานคล้ายคลึงกับ Promise ของ JavaScript เพื่อเพิ่มความสะดวกในการเขียน Gamemode
pub struct Promise<T> {
    rx: tokio::sync::oneshot::Receiver<T>,
}

impl<T: Send + 'static> Promise<T> {
    /// สร้าง Promise ชุดใหม่ ฟังก์ชันภายในจะถูกส่งไปรันบน Main thread ของ SA-MP ทันที
    /// และรอรับค่าในจังหวะที่สั่ง `resolve(value)` คล้ายคลึงกับ Promise JS
    ///
    /// # ตัวอย่าง
    /// ```rust
    /// let player_name = Promise::new(|resolve| {
    ///     let name = player.get_name();
    ///     resolve(name);
    /// }).await.unwrap();
    /// ```
    pub fn new<F>(f: F) -> Self
    where
        F: FnOnce(Box<dyn FnOnce(T)>) + Send + 'static,
    {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let resolve = Box::new(move |val: T| {
            let _ = tx.send(val);
        });

        run_on_main_thread(move || {
            f(resolve);
        });

        Self { rx }
    }

    /// สั่งรันโค้ดบน Main Thread ของ SA-MP ทันที โดยที่ฟังก์ชันจะส่งผลลัพธ์กลับมาตอน await
    /// เหมาะสำหรับดึงค่าและทำ Synchronous logic แบบสั้นๆ
    ///
    /// # ตัวอย่าง
    /// ```rust
    /// let health = Promise::run(|| {
    ///     player.get_health()
    /// }).await.unwrap();
    /// ```
    pub fn run<F>(f: F) -> Self
    where
        F: FnOnce() -> T + Send + 'static,
    {
        let (tx, rx) = tokio::sync::oneshot::channel();
        run_on_main_thread(move || {
            let _ = tx.send(f());
        });

        Self { rx }
    }
}

impl<T> Future for Promise<T> {
    type Output = Result<T, tokio::sync::oneshot::error::RecvError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.rx).poll(cx)
    }
}
