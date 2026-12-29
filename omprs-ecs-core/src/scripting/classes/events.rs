//! Inbound open.mp Class event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerRequestClassArgs {
    player: *const *const std::ffi::c_void,
    class_id: *const i32,
}

/// Forwards open.mp `OnPlayerRequestClass` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerRequestClass(
    args: *const EventArgs<OnPlayerRequestClassArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerRequestClass", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_request_class(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.class_id),
            ))
        })
        .unwrap_or(true)
    })
}
