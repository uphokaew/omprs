//! Inbound open.mp Actor event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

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

/// Forwards open.mp `OnPlayerGiveDamageActor` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerGiveDamageActor(
    args: *const EventArgs<OnPlayerGiveDamageActorArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerGiveDamageActor", (), || unsafe {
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
    })
}

#[repr(C)]
pub struct OnActorStreamInArgs {
    actor: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnActorStreamIn` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnActorStreamIn(args: *const EventArgs<OnActorStreamInArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnActorStreamIn", (), || unsafe {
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
    })
}

#[repr(C)]
pub struct OnActorStreamOutArgs {
    actor: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnActorStreamOut` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnActorStreamOut(args: *const EventArgs<OnActorStreamOutArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnActorStreamOut", (), || unsafe {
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
    })
}
