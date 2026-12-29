//! Inbound open.mp Vehicle event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use super::{UnoccupiedVehicleUpdate, Vehicle};
use crate::{events::EventArgs, players::Player, runtime::each_module, types::vector::Vector3};

#[repr(C)]
pub struct OnVehicleStreamInArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnVehicleStreamIn` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleStreamIn(args: *const EventArgs<OnVehicleStreamInArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleStreamIn", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_vehicle_stream_in(
                Vehicle::new((*args).value(|a| a.vehicle)),
                Player::new((*args).value(|a| a.player)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnVehicleStreamOutArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnVehicleStreamOut` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleStreamOut(args: *const EventArgs<OnVehicleStreamOutArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleStreamOut", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_vehicle_stream_out(
                Vehicle::new((*args).value(|a| a.vehicle)),
                Player::new((*args).value(|a| a.player)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnVehicleDeathArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnVehicleDeath` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleDeath(args: *const EventArgs<OnVehicleDeathArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleDeath", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_vehicle_death(
                Vehicle::new((*args).value(|a| a.vehicle)),
                Player::new((*args).value(|a| a.player)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerEnterVehicleArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    passenger: *const bool,
}

/// Forwards open.mp `OnPlayerEnterVehicle` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEnterVehicle(
    args: *const EventArgs<OnPlayerEnterVehicleArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEnterVehicle", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_enter_vehicle(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.passenger),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerExitVehicleArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerExitVehicle` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerExitVehicle(
    args: *const EventArgs<OnPlayerExitVehicleArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerExitVehicle", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_exit_vehicle(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnVehicleDamageStatusUpdateArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnVehicleDamageStatusUpdate` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleDamageStatusUpdate(
    args: *const EventArgs<OnVehicleDamageStatusUpdateArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleDamageStatusUpdate", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_vehicle_damage_status_update(
                Vehicle::new((*args).value(|a| a.vehicle)),
                Player::new((*args).value(|a| a.player)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnVehiclePaintJobArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    paint_job: *const i32,
}

/// Forwards open.mp `OnVehiclePaintJob` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehiclePaintJob(
    args: *const EventArgs<OnVehiclePaintJobArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehiclePaintJob", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_vehicle_paint_job(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.paint_job),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnVehicleModArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    component: *const i32,
}

/// Forwards open.mp `OnVehicleMod` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleMod(args: *const EventArgs<OnVehicleModArgs>) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleMod", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_vehicle_mod(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.component),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnVehicleResprayArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    color1: *const i32,
    color2: *const i32,
}

/// Forwards open.mp `OnVehicleRespray` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleRespray(
    args: *const EventArgs<OnVehicleResprayArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleRespray", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_vehicle_respray(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.color1),
                (*args).value(|a| a.color2),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnEnterExitModShopArgs {
    player: *const *const std::ffi::c_void,
    enter_exit: *const i32,
    interior_id: *const i32,
}

/// Forwards open.mp `OnEnterExitModShop` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnEnterExitModShop(args: *const EventArgs<OnEnterExitModShopArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnEnterExitModShop", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_enter_exit_mod_shop(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.enter_exit) != 0,
                (*args).value(|a| a.interior_id),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnVehicleSpawnArgs {
    vehicle: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnVehicleSpawn` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleSpawn(args: *const EventArgs<OnVehicleSpawnArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleSpawn", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_vehicle_spawn(Vehicle::new((*args).value(|a| a.vehicle)));
            None
        });
    })
}

#[repr(C)]
pub struct OnUnoccupiedVehicleUpdateArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
    seat: *const i32,
    pos_x: *const f32,
    pos_y: *const f32,
    pos_z: *const f32,
    velocity_x: *const f32,
    velocity_y: *const f32,
    velocity_z: *const f32,
}

/// Forwards open.mp `OnUnoccupiedVehicleUpdate` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnUnoccupiedVehicleUpdate(
    args: *const EventArgs<OnUnoccupiedVehicleUpdateArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnUnoccupiedVehicleUpdate", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_unoccupied_vehicle_update(
                Vehicle::new((*args).value(|a| a.vehicle)),
                Player::new((*args).value(|a| a.player)),
                UnoccupiedVehicleUpdate {
                    seat: (*args).value(|a| a.seat),
                    position: Vector3::new(
                        (*args).value(|a| a.pos_x),
                        (*args).value(|a| a.pos_y),
                        (*args).value(|a| a.pos_z),
                    ),
                    velocity: Vector3::new(
                        (*args).value(|a| a.velocity_x),
                        (*args).value(|a| a.velocity_y),
                        (*args).value(|a| a.velocity_z),
                    ),
                },
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnTrailerUpdateArgs {
    player: *const *const std::ffi::c_void,
    trailer: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnTrailerUpdate` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnTrailerUpdate(
    args: *const EventArgs<OnTrailerUpdateArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnTrailerUpdate", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_trailer_update(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.trailer)),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnVehicleSirenStateChangeArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    siren_state: *const i32,
}

/// Forwards open.mp `OnVehicleSirenStateChange` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnVehicleSirenStateChange(
    args: *const EventArgs<OnVehicleSirenStateChangeArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnVehicleSirenStateChange", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_vehicle_siren_state_change(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.siren_state),
            ))
        })
        .unwrap_or(true)
    })
}
