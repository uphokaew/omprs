#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerRequestClassArgs {
    player: *const *const std::ffi::c_void,
    class_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerRequestClass(
    args: *const EventArgs<OnPlayerRequestClassArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_request_class(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).class_id */ (*args).value(|a| a.class_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}
