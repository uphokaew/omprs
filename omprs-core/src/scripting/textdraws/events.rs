#![allow(clippy::all)]
use super::{PlayerTextDraw, TextDraw};
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerCancelTextDrawSelectionArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerCancelTextDrawSelection(
    args: *const EventArgs<OnPlayerCancelTextDrawSelectionArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_cancel_text_draw_selection(Player::new(
                (*args).value(|a| a.player),
            )))
        })
        .unwrap_or(true)
    }
}

#[repr(C)]
pub struct OnPlayerCancelPlayerTextDrawSelectionArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerCancelPlayerTextDrawSelection(
    args: *const EventArgs<OnPlayerCancelPlayerTextDrawSelectionArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_cancel_player_text_draw_selection(Player::new(
                (*args).value(|a| a.player),
            )))
        })
        .unwrap_or(true)
    }
}

#[repr(C)]
pub struct OnPlayerClickTextDrawArgs {
    player: *const *const std::ffi::c_void,
    textdraw: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerClickTextDraw(
    args: *const EventArgs<OnPlayerClickTextDrawArgs>,
) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnPlayerClickPlayerTextDrawArgs {
    player: *const *const std::ffi::c_void,
    textdraw: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerClickPlayerTextDraw(
    args: *const EventArgs<OnPlayerClickPlayerTextDrawArgs>,
) {
    unsafe {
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
    }
}
