#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};

use super::GangZone;

#[repr(C)]
pub struct OnPlayerEnterGangZoneArgs {
    player: *const *const std::ffi::c_void,
    zone: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerEnterGangZone(
    args: *const EventArgs<OnPlayerEnterGangZoneArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_enter_gang_zone(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                GangZone::new(/* *(*(*args).list).zone */ (*args).value(|a| a.zone)),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerLeaveGangZoneArgs {
    player: *const *const std::ffi::c_void,
    zone: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerLeaveGangZone(
    args: *const EventArgs<OnPlayerLeaveGangZoneArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_leave_gang_zone(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                GangZone::new(/* *(*(*args).list).zone */ (*args).value(|a| a.zone)),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerClickGangZoneArgs {
    player: *const *const std::ffi::c_void,
    zone: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerClickGangZone(
    args: *const EventArgs<OnPlayerClickGangZoneArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_click_gang_zone(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                GangZone::new(/* *(*(*args).list).zone */ (*args).value(|a| a.zone)),
            );
            None
        });
    }
}
