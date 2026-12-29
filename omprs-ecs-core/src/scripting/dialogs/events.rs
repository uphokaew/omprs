//! Inbound open.mp Dialog event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use crate::{
    events::EventArgs, players::Player, runtime::each_module, types::stringview::StringView,
};
use super::DialogResponse;
use num_traits::FromPrimitive;

#[repr(C)]
pub struct OnDialogResponseArgs {
    player: *const *const std::ffi::c_void,
    dialog_id: *const i32,
    response: *const i32,
    list_item: *const i32,
    input_text: *const StringView,
}

/// Forwards open.mp `OnDialogResponse` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnDialogResponse(args: *const EventArgs<OnDialogResponseArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnDialogResponse", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_dialog_response(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.dialog_id),
                DialogResponse::from_i32((*args).value(|a| a.response)).unwrap_or_default(),
                (*args).value(|a| a.list_item),
                ((*args).value(|a| a.input_text)).get_data(),
            );
            None
        });
    })
}
