#![allow(clippy::all)]
use crate::{
    events::EventArgs,
    runtime::{BEVY_APP, each_module},
    types::stringview::StringView,
};

#[repr(C)]
pub struct OnTickArgs {
    elapsed: *const i32,
}

/// ฟังก์ชัน Callback สำหรับระบบ OnTick ของเซิร์ฟเวอร์
/// นำมาขับเคลื่อนระบบรอบเวลา (Game Loop) ของ Bevy App และกระจายเหตุการณ์ให้กับสคริปต์
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnTick(args: *const EventArgs<OnTickArgs>) {
    unsafe {
        if args.is_null() {
            return;
        }
        let elapsed_us = (*args).value(|a| a.elapsed);
        let elapsed = elapsed_us / 1000;

        // ดึงฟังก์ชันที่รอการดีเฟอร์มารันบน Main Thread ก่อนรัน Bevy
        let api_calls = crate::runtime::API_QUEUE.with_borrow_mut(|q| std::mem::take(q));
        for callback in api_calls {
            callback();
        }

        // อัปเดตเฟรมของ Bevy ECS พร้อมระบบป้องกันการรันถี่เกินไป (Tick Throttling)
        BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                let throttle_ms = app
                    .world()
                    .get_resource::<crate::runtime::BevyTickConfig>()
                    .map(|cfg| cfg.throttle_ms)
                    .unwrap_or(0); // 0 = รันปกติในทุกๆ ติ๊กเวลาของ open.mp

                if throttle_ms <= 0 {
                    app.update();
                } else {
                    static mut ACCUMULATED_MS: i32 = 0;
                    ACCUMULATED_MS += elapsed;
                    if ACCUMULATED_MS >= throttle_ms {
                        app.update();
                        ACCUMULATED_MS = 0;
                    }
                }
            }
        });

        // กระจายเหตุการณ์ไปยังโมดูลแบบดั้งเดิม
        each_module(move |script| {
            script.on_tick(elapsed);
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
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnRconLoginAttempt(
    args: *const EventArgs<OnRconLoginAttemptArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_rcon_login_attempt(
                ((*args).value(|a| a.address)).get_data(),
                ((*args).value(|a| a.password)).get_data(),
                (*args).value(|a| a.success),
            ))
        })
        .unwrap_or(true)
    }
}
