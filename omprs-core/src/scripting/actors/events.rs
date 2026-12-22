#![allow(clippy::all)]
use super::Actor;
use crate::{events::EventArgs, players::{BodyPart, Player}, runtime::each_module};
use num_traits::FromPrimitive;

#[repr(C)]
pub struct OnPlayerGiveDamageActorArgs {
    player: *const *const std::ffi::c_void,
    actor: *const *const std::ffi::c_void,
    amount: *const f32,
    weapon: *const i32,
    part: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerGiveDamageActor(
    args: *const EventArgs<OnPlayerGiveDamageActorArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }

        each_module(move |script| {
            script.on_player_give_damage_actor(
                Player::new((*args).value(|a| a.player)),
                Actor::new((*args).value(|a| a.actor)),
                (*args).value(|a| a.amount),
                (*args).value(|a| a.weapon),
                BodyPart::from_i32((*args).value(|a| a.part)).unwrap_or_default(),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnActorStreamInArgs {
    actor: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnActorStreamIn(args: *const EventArgs<OnActorStreamInArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }

        each_module(move |script| {
            script.on_actor_stream_in(
                Actor::new((*args).value(|a| a.actor)),
                Player::new((*args).value(|a| a.for_player)),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnActorStreamOutArgs {
    actor: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnActorStreamOut(args: *const EventArgs<OnActorStreamOutArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }

        each_module(move |script| {
            script.on_actor_stream_out(
                Actor::new((*args).value(|a| a.actor)),
                Player::new((*args).value(|a| a.for_player)),
            );
            None
        });
    }
}
