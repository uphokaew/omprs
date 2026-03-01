#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

use super::{PlayerTextDraw, TextDraw};

#[repr(C)]
pub struct OnPlayerCancelTextDrawSelectionArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerCancelTextDrawSelection(
    args: *const EventArgs<OnPlayerCancelTextDrawSelectionArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_cancel_text_draw_selection(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            ));
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerCancelPlayerTextDrawSelectionArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerCancelPlayerTextDrawSelection(
    args: *const EventArgs<OnPlayerCancelPlayerTextDrawSelectionArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_cancel_player_text_draw_selection(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            ));
            None
        });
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
        each_module(move |mut script| {
            script.on_player_click_text_draw(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                TextDraw::new(
                    /* *(*(*args).list).textdraw */ (*args).value(|a| a.textdraw),
                ),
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
        each_module(move |mut script| {
            script.on_player_click_player_text_draw(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                PlayerTextDraw::new(
                    /* *(*(*args).list).textdraw */ (*args).value(|a| a.textdraw),
                    Player::new(
                        /* *(*(*args).list).player */ (*args).value(|a| a.player),
                    ),
                ),
            );
            None
        });
    }
}
