//! Inbound open.mp TextDraw event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use super::{PlayerTextDraw, TextDraw};
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerCancelTextDrawSelectionArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerCancelTextDrawSelection` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerCancelTextDrawSelection(
    args: *const EventArgs<OnPlayerCancelTextDrawSelectionArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerCancelTextDrawSelection", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_cancel_text_draw_selection(Player::new(
                (*args).value(|a| a.player),
            )))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerCancelPlayerTextDrawSelectionArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerCancelPlayerTextDrawSelection` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerCancelPlayerTextDrawSelection(
    args: *const EventArgs<OnPlayerCancelPlayerTextDrawSelectionArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerCancelPlayerTextDrawSelection", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_cancel_player_text_draw_selection(Player::new(
                (*args).value(|a| a.player),
            )))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerClickTextDrawArgs {
    player: *const *const std::ffi::c_void,
    textdraw: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerClickTextDraw` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerClickTextDraw(
    args: *const EventArgs<OnPlayerClickTextDrawArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerClickTextDraw", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_click_text_draw(
                Player::new((*args).value(|a| a.player)),
                TextDraw::new((*args).value(|a| a.textdraw)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerClickPlayerTextDrawArgs {
    player: *const *const std::ffi::c_void,
    textdraw: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerClickPlayerTextDraw` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerClickPlayerTextDraw(
    args: *const EventArgs<OnPlayerClickPlayerTextDrawArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerClickPlayerTextDraw", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_click_player_text_draw(
                Player::new((*args).value(|a| a.player)),
                PlayerTextDraw::new(
                    (*args).value(|a| a.textdraw),
                    Player::new((*args).value(|a| a.player)),
                ),
            );
            None
        });
    })
}
