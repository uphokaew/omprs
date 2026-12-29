//! Inbound open.mp Menu event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerSelectedMenuRowArgs {
    player: *const *const std::ffi::c_void,
    row: *const i32,
}

/// Forwards open.mp `OnPlayerSelectedMenuRow` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerSelectedMenuRow(
    args: *const EventArgs<OnPlayerSelectedMenuRowArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerSelectedMenuRow", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_selected_menu_row(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.row),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerExitedMenuArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerExitedMenu` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerExitedMenu(args: *const EventArgs<OnPlayerExitedMenuArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerExitedMenu", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_exited_menu(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}
