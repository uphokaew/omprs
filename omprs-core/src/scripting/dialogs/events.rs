#![allow(clippy::all)]
use crate::{
    events::EventArgs, players::Player, runtime::each_module, types::stringview::StringView,
};
use std::mem::transmute;

#[repr(C)]
pub struct OnDialogResponseArgs {
    player: *const *const std::ffi::c_void,
    dialog_id: *const i32,
    response: *const i32,
    list_item: *const i32,
    input_text: *const StringView,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnDialogResponse(args: *const EventArgs<OnDialogResponseArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_dialog_response(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).dialog_id */ (*args).value(|a| a.dialog_id),
                transmute(
                    /* *(*(*args).list).response */ (*args).value(|a| a.response),
                ),
                /* *(*(*args).list).list_item */ (*args).value(|a| a.list_item),
                (/* *(*(*args).list).input_text */(*args).value(|a| a.input_text)).get_data(),
            );
            None
        });
    }
}
