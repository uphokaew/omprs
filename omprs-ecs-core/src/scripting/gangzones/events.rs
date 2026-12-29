//! Inbound open.mp GangZone event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use super::GangZone;
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerEnterGangZoneArgs {
    player: *const *const std::ffi::c_void,
    zone: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerEnterGangZone` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEnterGangZone(
    args: *const EventArgs<OnPlayerEnterGangZoneArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEnterGangZone", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_enter_gang_zone(
                Player::new((*args).value(|a| a.player)),
                GangZone::new((*args).value(|a| a.zone)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerLeaveGangZoneArgs {
    player: *const *const std::ffi::c_void,
    zone: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerLeaveGangZone` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerLeaveGangZone(
    args: *const EventArgs<OnPlayerLeaveGangZoneArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerLeaveGangZone", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_leave_gang_zone(
                Player::new((*args).value(|a| a.player)),
                GangZone::new((*args).value(|a| a.zone)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerClickGangZoneArgs {
    player: *const *const std::ffi::c_void,
    zone: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerClickGangZone` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerClickGangZone(
    args: *const EventArgs<OnPlayerClickGangZoneArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerClickGangZone", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_click_gang_zone(
                Player::new((*args).value(|a| a.player)),
                GangZone::new((*args).value(|a| a.zone)),
            );
            None
        });
    })
}
