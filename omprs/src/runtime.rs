//! โมดูลรันไทม์ฝั่ง Gamemode
pub use omprs_core::runtime::{register_app, BEVY_APP, Runtime};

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

