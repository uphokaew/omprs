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
        let api_calls = crate::runtime::API_QUEUE.with_borrow_mut(|q| std::mem::take(q));
        for callback in api_calls {
            callback();
        }
        if let Some((_, rx)) = crate::runtime::ASYNC_QUEUE.get() {
            while let Ok(callback) = rx.try_recv() {
                callback();
            }
        }
        
        // ขยับเวลาของ LocalSet เพื่อให้ Future ที่ค้างอยู่ได้ทำงานต่อ
        if let Some(rt) = crate::runtime::TOKIO_RT.get() {
            crate::runtime::LOCAL_SET.with(|ls| {
                rt.block_on(ls.borrow().run_until(async {
                    // ปล่อยให้ Task อื่นๆ ใน LocalSet ได้รับโอกาสรันในรอบ Tick นี้
                    tokio::task::yield_now().await;
                }));
            });
        }

        each_module(move |script| {
            script.on_tick((*args).value(|a| a.elapsed));
            None
        });
    }
}

#[repr(C)]
pub struct OnConsoleTextArgs {
    command: *const StringView,
    parameters: *const StringView,
}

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
        each_module(move |script| {
            Some(script.on_rcon_login_attempt(
                ((*args).value(|a| a.address)).get_data(),
                ((*args).value(|a| a.password)).get_data(),
                (*args).value(|a| a.success),
            ))
        })
        .unwrap_or_default()
    }
}
