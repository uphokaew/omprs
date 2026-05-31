#![allow(clippy::all)]
use crate::{events::EventArgs, runtime::{each_module, BEVY_APP}, types::stringview::StringView};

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
        let elapsed = (*args).value(|a| a.elapsed);

        // ดึงฟังก์ชันที่รอการดีเฟอร์มารันบน Main Thread ก่อนรัน Bevy
        let api_calls = crate::runtime::API_QUEUE.with_borrow_mut(|q| std::mem::take(q));
        for callback in api_calls {
            callback();
        }

        // อัปเดตเฟรมของ Bevy ECS
        BEVY_APP.with_borrow_mut(|app_opt| {
            if let Some(app) = app_opt.as_mut() {
                app.update();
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
