#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerSelectedMenuRowArgs {
    player: *const *const std::ffi::c_void,
    row: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerSelectedMenuRow(
    args: *const EventArgs<OnPlayerSelectedMenuRowArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_selected_menu_row(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).row */ (*args).value(|a| a.row),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerExitedMenuArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerExitedMenu(args: *const EventArgs<OnPlayerExitedMenuArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_exited_menu(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            ));
            None
        });
    }
}
