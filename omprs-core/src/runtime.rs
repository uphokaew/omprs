//! ตัวควบคุมวงจรเวลาและสถานะแอปพลิเคชัน Bevy (Bevy Runtime & Execution)
use crate::events::Events;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    rc::Rc,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
};

/// จำนวน callback สูงสุดเริ่มต้นที่ดึงจาก `API_QUEUE` มารันต่อ 1 `OMPRS_OnTick` เพื่อกัน tick กระตุก
pub const DEFAULT_API_QUEUE_BUDGET: usize = 64;

/// ค่าเริ่มต้นสำหรับแจ้งเตือน backpressure เมื่อ `API_QUEUE` มีงานค้างสูงเกินกำหนด
pub const DEFAULT_API_QUEUE_WARN_THRESHOLD: usize = 1024;

static API_QUEUE_BUDGET: AtomicUsize = AtomicUsize::new(DEFAULT_API_QUEUE_BUDGET);
static API_QUEUE_WARN_THRESHOLD: AtomicUsize = AtomicUsize::new(DEFAULT_API_QUEUE_WARN_THRESHOLD);
static API_QUEUE_BACKPRESSURE_WARNED: AtomicBool = AtomicBool::new(false);

/// คิวเก็บ API Call แบบ thread-safe เพื่อส่งงานจากเธรดอื่นกลับไปรันบน Main Thread ใน `OMPRS_OnTick`
pub static API_QUEUE: Mutex<VecDeque<Box<dyn FnOnce() + Send>>> = Mutex::new(VecDeque::new());

/// ตั้งค่าจำนวน callback สูงสุดที่ดึงจาก `API_QUEUE` ต่อ 1 `OMPRS_OnTick` (ขั้นต่ำ 1)
pub fn set_api_queue_budget(budget: usize) {
    API_QUEUE_BUDGET.store(budget.max(1), Ordering::Relaxed);
}

/// อ่านค่า `API_QUEUE` budget ปัจจุบันต่อ 1 `OMPRS_OnTick`
#[must_use]
pub fn api_queue_budget() -> usize {
    API_QUEUE_BUDGET.load(Ordering::Relaxed)
}

/// ตั้งค่าขีดแจ้งเตือน backpressure เมื่อจำนวนงานค้างใน `API_QUEUE` ถึงหรือเกินค่านี้
pub fn set_api_queue_warn_threshold(threshold: usize) {
    API_QUEUE_WARN_THRESHOLD.store(threshold.max(1), Ordering::Relaxed);
}

/// จำนวนงานที่ค้างอยู่ใน `API_QUEUE` ขณะนี้
#[must_use]
pub fn api_queue_len() -> usize {
    API_QUEUE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len()
}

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
    let len = queue.len();
    let threshold = API_QUEUE_WARN_THRESHOLD.load(Ordering::Relaxed);
    if len >= threshold {
        if !API_QUEUE_BACKPRESSURE_WARNED.swap(true, Ordering::Relaxed) {
            log::warn!(
                "API_QUEUE backpressure: {len} queued callbacks (threshold: {threshold}).                  Consider increasing api_queue_budget or throttling worker producers."
            );
        }
    } else if len < threshold / 2 {
        API_QUEUE_BACKPRESSURE_WARNED.store(false, Ordering::Relaxed);
    }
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

/// โทเค็นระบุ session ของผู้เล่นแต่ละครั้ง เพื่อกันปัญหา `player_id` ถูกใช้ซ้ำระหว่างรอผล async I/O
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionToken {
    pub player_id: i32,
    pub generation: u64,
}

/// ตัวติดตาม session/generation ของผู้เล่นแบบ thread-safe สำหรับใช้ร่วมกับ `queue_api_call` / `queue_world_call`
#[derive(Debug, Default)]
pub struct PlayerSessionTracker {
    next_generation: AtomicU64,
    active: Mutex<HashMap<i32, u64>>,
}

impl PlayerSessionTracker {
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_generation: AtomicU64::new(1),
            active: Mutex::new(HashMap::new()),
        }
    }

    /// เรียกใน `on_player_connect` เพื่อออก `SessionToken` ใหม่ให้ผู้เล่น
    pub fn begin_session(&self, player_id: i32) -> SessionToken {
        let generation = self.next_generation.fetch_add(1, Ordering::Relaxed);
        let mut active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.insert(player_id, generation);
        SessionToken {
            player_id,
            generation,
        }
    }

    /// เรียกใน `on_player_disconnect` เพื่อยกเลิก session ปัจจุบันของผู้เล่น
    pub fn end_session(&self, player_id: i32) {
        let mut active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.remove(&player_id);
    }

    /// ตรวจสอบว่า `token` ยังเป็น session ปัจจุบันของผู้เล่นอยู่หรือไม่ก่อนอัปเดตสถานะเกม
    #[must_use]
    pub fn is_valid(&self, token: SessionToken) -> bool {
        let active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        active.get(&token.player_id).copied() == Some(token.generation)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_API_QUEUE_BUDGET, PlayerSessionTracker, api_queue_budget, drain_api_queue,
        drain_api_queue_limited, queue_api_call, set_api_queue_budget,
    };
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[test]
    fn api_queue_respects_limit() {
        let _ = drain_api_queue();
        let count = Arc::new(AtomicUsize::new(0));
        for _ in 0..5 {
            let c = Arc::clone(&count);
            queue_api_call(Box::new(move || {
                c.fetch_add(1, Ordering::SeqCst);
            }));
        }

        let batch = drain_api_queue_limited(2);
        assert_eq!(batch.len(), 2);
        for cb in batch {
            cb();
        }
        assert_eq!(count.load(Ordering::SeqCst), 2);

        let rest = drain_api_queue();
        assert_eq!(rest.len(), 3);
        for cb in rest {
            cb();
        }
        assert_eq!(count.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn api_queue_budget_setter_clamps_to_at_least_one() {
        let prev = api_queue_budget();
        set_api_queue_budget(0);
        assert_eq!(api_queue_budget(), 1);
        set_api_queue_budget(128);
        assert_eq!(api_queue_budget(), 128);
        set_api_queue_budget(prev.max(DEFAULT_API_QUEUE_BUDGET));
    }

    #[test]
    fn session_tracker_rejects_reused_player_id() {
        let tracker = PlayerSessionTracker::new();
        let first = tracker.begin_session(7);
        assert!(tracker.is_valid(first));

        tracker.end_session(7);
        assert!(!tracker.is_valid(first));

        let second = tracker.begin_session(7);
        assert!(!tracker.is_valid(first));
        assert!(tracker.is_valid(second));
        assert_ne!(first.generation, second.generation);
    }
}
