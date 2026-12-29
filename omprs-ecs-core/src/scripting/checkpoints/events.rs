//! Inbound open.mp Checkpoint event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerEnterCheckpointArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerEnterCheckpoint` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEnterCheckpoint(
    args: *const EventArgs<OnPlayerEnterCheckpointArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEnterCheckpoint", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_enter_checkpoint(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerLeaveCheckpointArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerLeaveCheckpoint` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerLeaveCheckpoint(
    args: *const EventArgs<OnPlayerLeaveCheckpointArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerLeaveCheckpoint", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_leave_checkpoint(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerEnterRaceCheckpointArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerEnterRaceCheckpoint` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEnterRaceCheckpoint(
    args: *const EventArgs<OnPlayerEnterRaceCheckpointArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEnterRaceCheckpoint", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_enter_race_checkpoint(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerLeaveRaceCheckpointArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerLeaveRaceCheckpoint` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerLeaveRaceCheckpoint(
    args: *const EventArgs<OnPlayerLeaveRaceCheckpointArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerLeaveRaceCheckpoint", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_leave_race_checkpoint(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}
