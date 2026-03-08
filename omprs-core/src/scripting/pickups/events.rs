#![allow(clippy::all)]
use super::Pickup;
use crate::{events::EventArgs, players::Player, runtime::each_module};

#[repr(C)]
pub struct OnPlayerPickUpPickupArgs {
    player: *const *const std::ffi::c_void,
    pickup: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerPickUpPickup(
    args: *const EventArgs<OnPlayerPickUpPickupArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_pick_up_pickup(
                Player::new((*args).value(|a| a.player)),
                Pickup::new((*args).value(|a| a.pickup)),
            );
            None
        });
    }
}
