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

        // ดึงฟังก์ชันที่รอการดีเฟอร์มารันบน Main Thread ตาม budget ต่อติ๊กเพื่อกัน tick กระตุก
        let api_calls =
            crate::runtime::drain_api_queue_limited(crate::runtime::api_queue_budget());
        for callback in api_calls {
            callback();
        }

        // RAII guard สำหรับคืน App กลับเข้า BEVY_APP แม้ app.update() จะ panic (เช่น dev build)
        struct AppRestoreGuard(Option<bevy_app::App>);
        impl Drop for AppRestoreGuard {
            fn drop(&mut self) {
                if let Some(app) = self.0.take() {
                    BEVY_APP.with_borrow_mut(|app_opt| {
                        if app_opt.is_none() {
                            *app_opt = Some(app);
                        }
                    });
                }
            }
        }

        // นำ App ออกจาก BEVY_APP ชั่วคราวระหว่างรัน app.update() เพื่อป้องกัน BorrowMutError จาก re-entrancy
        let mut guard = AppRestoreGuard(BEVY_APP.with_borrow_mut(|app_opt| app_opt.take()));
        if let Some(app) = guard.0.as_mut() {
            let throttle_ms = app
                .world()
                .get_resource::<crate::runtime::BevyTickConfig>()
                .map(|cfg| cfg.throttle_ms)
                .unwrap_or(0); // 0 = รันปกติในทุกๆ ติ๊กเวลาของ open.mp

            if throttle_ms <= 0 {
                app.update();
            } else {
                // สะสมเป็นไมโครวินาทีเพื่อกันการปัดเศษเป็น 0 บนติ๊กที่เร็วกว่า 1ms
                thread_local! {
                    static ACCUMULATED_US: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
                }
                let throttle_us = i64::from(throttle_ms).saturating_mul(1000);
                let should_update = ACCUMULATED_US.with(|acc| {
                    let total = acc.get().saturating_add(i64::from(elapsed_us.max(0)));
                    if total >= throttle_us {
                        acc.set(0);
                        true
                    } else {
                        acc.set(total);
                        false
                    }
                });
                if should_update {
                    app.update();
                }
            }
        }
        drop(guard);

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

/// ฟังก์ชัน Callback เมื่อมีคำสั่งถูกพิมพ์ใน server console
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnConsoleText(
    args: *const EventArgs<OnConsoleTextArgs>,
) -> bool {
    // SAFETY: Caller (open.mp C-API) passes valid `EventArgs` or null.
    unsafe {
        if args.is_null() {
            return false;
        }
        let command = ((*args).value(|a| a.command)).get_data();
        let parameters = ((*args).value(|a| a.parameters)).get_data();
        each_module(move |script| Some(script.on_console_text(command.clone(), parameters.clone())))
            .unwrap_or(false)
    }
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
            return false;
        }
        each_module(move |script| {
            Some(script.on_rcon_login_attempt(
                ((*args).value(|a| a.address)).get_data(),
                ((*args).value(|a| a.password)).get_data(),
                (*args).value(|a| a.success),
            ))
        })
        .unwrap_or(false)
    }
}
