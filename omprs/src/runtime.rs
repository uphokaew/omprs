//! โมดูลรันไทม์ฝั่ง Gamemode
pub use omprs_core::runtime::{
    BEVY_APP, PlayerSessionTracker, Runtime, SessionToken, api_queue_budget, api_queue_len,
    queue_api_call, queue_world_call, register_app, set_api_queue_budget,
    set_api_queue_warn_threshold,
};

/// ลงทะเบียนระบบ Gamemode/Plugins เข้ากับ Runtime
#[macro_export]
macro_rules! register {
    ($($name:expr),+ $(,)?) => {
        {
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
