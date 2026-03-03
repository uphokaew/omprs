#![allow(clippy::all)]

use crate::{events::EventArgs, runtime::each_module, types::stringview::StringView};

#[repr(C)]
pub struct OnTickArgs {
    elapsed: *const i32,
}

/// ฟังก์ชัน Callback พื้นฐานสำหรับการจัดการ `OnTick`
/// รับพารามิเตอร์ `args` ที่เป็น Pointer จาก C++ และกระจาย Event นี้ให้กับทุก Module
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnTick(args: *const EventArgs<OnTickArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        // 1. ระบายคิว API กลับไปยังเกม (Sync API Queue)
        let api_calls: Vec<_> =
            crate::runtime::API_QUEUE.with_borrow_mut(|queue| std::mem::take(queue));
        // drop mutable reference to api queue before calling api callbacks
        for callback in api_calls {
            callback();
        }

        // 2. ระบายคิว Async จาก Tokio (Cross-thread Queue)
        if let Some((_, rx_lock)) = crate::runtime::ASYNC_QUEUE.get() {
            if let Ok(rx) = rx_lock.try_lock() {
                // ใช้ try_lock เพื่อป้องกัน Main Thread กระตุก (Sluggish) ถ้ารันไทม์ล็อคไว้อยู่
                while let Ok(callback) = rx.try_recv() {
                    callback(); // รันได้อย่างปลอดภัยบน Main Thread ของเกม!
                }
            }
        }

        // 3. ป้อน Event OnTick ตามปกติ
        each_module(move |mut script| {
            script.on_tick(
                /* *(*(*args).list).elapsed */ (*args).value(|a| a.elapsed),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnConsoleTextArgs {
    command: *const StringView,
    parameters: *const StringView,
}

// #[unsafe(no_mangle)]
// pub unsafe extern "C" fn OMPRS_OnConsoleText(args: *const EventArgs<OnConsoleTextArgs>) -> bool {
//     if args.is_null() { return Default::default(); }
//     each_script(|mut script| {
//         Some(script.on_console_text(
//             (/* *(*(*args).list).command */ (*args).value(|a| a.command)).get_data(),
//             (/* *(*(*args).list).parameters */ (*args).value(|a| a.parameters)).get_data(),
//         ))
//     })
//     /* .unwrap() */ .unwrap_or_default()
// }

#[repr(C)]
pub struct OnRconLoginAttemptArgs {
    address: *const StringView,
    password: *const StringView,
    success: *const bool,
}

/// ฟังก์ชัน Callback เมื่อมีความพยายามในการล็อคอิน RCON
/// คืนค่า `bool` เพื่อบ่งบอกว่าอนุญาตหรือปฏิเสธ
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnRconLoginAttempt(
    args: *const EventArgs<OnRconLoginAttemptArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_rcon_login_attempt(
                (/* *(*(*args).list).address */(*args).value(|a| a.address)).get_data(),
                (/* *(*(*args).list).password */(*args).value(|a| a.password)).get_data(),
                /* *(*(*args).list).success */ (*args).value(|a| a.success),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}
