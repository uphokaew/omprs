//! Inbound open.mp Core event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use crate::{
    events::EventArgs,
    runtime::{
        BEVY_APP, DeltaTime, catch_ffi_panic, each_module, record_tick_duration_us,
        run_api_queue_budgeted,
    },
    types::stringview::StringView,
};
use std::time::Instant;

#[repr(C)]
pub struct OnTickArgs {
    elapsed: *const i32,
}

/// Callback for open.mp's main tick loop driving `API_QUEUE`, `DeltaTime`, Bevy `Update`, and `TickEvent`.
/// Forwards open.mp `OnTick` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnTick(args: *const EventArgs<OnTickArgs>) {
    catch_ffi_panic("OMPRS_ECS_OnTick", (), || unsafe {
        if args.is_null() {
            return;
        }
        let tick_start = Instant::now();
        let elapsed_us = (*args).value(|a| a.elapsed);
        let elapsed_ms = elapsed_us / 1000;

        run_api_queue_budgeted();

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

        let mut guard = AppRestoreGuard(BEVY_APP.with_borrow_mut(|app_opt| app_opt.take()));
        if let Some(app) = guard.0.as_mut() {
            let throttle_ms = app
                .world()
                .get_resource::<crate::runtime::BevyTickConfig>()
                .map(|cfg| cfg.throttle_ms)
                .unwrap_or(0);

            if throttle_ms <= 0 {
                app.insert_resource(DeltaTime::from_micros(i64::from(elapsed_us)));
                app.update();
            } else {
                thread_local! {
                    static ACCUMULATED_US: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
                }
                let throttle_us = i64::from(throttle_ms).saturating_mul(1000);
                let step_us = ACCUMULATED_US.with(|acc| {
                    let total = acc.get().saturating_add(i64::from(elapsed_us.max(0)));
                    if total >= throttle_us {
                        acc.set(total - throttle_us);
                        Some(throttle_us)
                    } else {
                        acc.set(total);
                        None
                    }
                });
                if let Some(dt_us) = step_us {
                    app.insert_resource(DeltaTime::from_micros(dt_us));
                    app.update();
                }
            }
        }
        drop(guard);

        each_module(move |script| {
            script.on_tick(elapsed_ms);
            None
        });

        let took_us = u64::try_from(tick_start.elapsed().as_micros()).unwrap_or(u64::MAX);
        record_tick_duration_us(took_us);
    });
}

#[repr(C)]
pub struct OnConsoleTextArgs {
    command: *const StringView,
    parameters: *const StringView,
}

/// Forwards open.mp `OnConsoleText` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnConsoleText(
    args: *const EventArgs<OnConsoleTextArgs>,
) -> bool {
    catch_ffi_panic("OMPRS_ECS_OnConsoleText", false, || unsafe {
        if args.is_null() {
            return false;
        }
        let command = ((*args).value(|a| a.command)).get_data();
        let parameters = ((*args).value(|a| a.parameters)).get_data();
        let mut cmd_slot = Some(command);
        let mut param_slot = Some(parameters);
        each_module(move |script| {
            let c = cmd_slot.take().unwrap_or_default();
            let p = param_slot.take().unwrap_or_default();
            Some(script.on_console_text(c, p))
        })
        .unwrap_or(false)
    })
}

#[repr(C)]
pub struct OnRconLoginAttemptArgs {
    address: *const StringView,
    password: *const StringView,
    success: *const bool,
}

/// Forwards open.mp `OnRconLoginAttempt` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnRconLoginAttempt(
    args: *const EventArgs<OnRconLoginAttemptArgs>,
) -> bool {
    catch_ffi_panic("OMPRS_ECS_OnRconLoginAttempt", false, || unsafe {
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
    })
}
