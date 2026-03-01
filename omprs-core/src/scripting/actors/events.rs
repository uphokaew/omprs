#![allow(clippy::all)]
use std::mem::transmute;

use crate::{events::EventArgs, players::Player, runtime::each_module};

use super::Actor;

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
        each_module(move |mut script| {
            script.on_player_give_damage_actor(
                Player::new(
                   (*args).value(|a| a.player),
                ),
                Actor::new(/* *(*(*args).list).actor */ (*args).value(|a| a.actor)),
                /* *(*(*args).list).amount */ (*args).value(|a| a.amount),
                /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon),
                transmute(/* *(*(*args).list).part */ (*args).value(|a| a.part)),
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
        each_module(move |mut script| {
            script.on_actor_stream_in(
                Actor::new(/* *(*(*args).list).actor */ (*args).value(|a| a.actor)),
                Player::new(
                    /* *(*(*args).list).for_player */ (*args).value(|a| a.for_player),
                ),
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
        each_module(move |mut script| {
            script.on_actor_stream_out(
                Actor::new(/* *(*(*args).list).actor */ (*args).value(|a| a.actor)),
                Player::new(
                    /* *(*(*args).list).for_player */ (*args).value(|a| a.for_player),
                ),
            );
            None
        });
    }
}
