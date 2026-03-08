#![allow(clippy::all)]
use super::{UnoccupiedVehicleUpdate, Vehicle};
use crate::{events::EventArgs, players::Player, runtime::each_module, types::vector::Vector3};
use std::mem::transmute;

#[repr(C)]
pub struct OnVehicleStreamInArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleStreamIn(args: *const EventArgs<OnVehicleStreamInArgs>) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnVehicleStreamOutArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleStreamOut(args: *const EventArgs<OnVehicleStreamOutArgs>) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnVehicleDeathArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleDeath(args: *const EventArgs<OnVehicleDeathArgs>) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnPlayerEnterVehicleArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    passenger: *const bool,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerEnterVehicle(
    args: *const EventArgs<OnPlayerEnterVehicleArgs>,
) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnPlayerExitVehicleArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerExitVehicle(
    args: *const EventArgs<OnPlayerExitVehicleArgs>,
) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnVehicleDamageStatusUpdateArgs {
    vehicle: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleDamageStatusUpdate(
    args: *const EventArgs<OnVehicleDamageStatusUpdateArgs>,
) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnVehiclePaintJobArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    paint_job: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehiclePaintJob(
    args: *const EventArgs<OnVehiclePaintJobArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            Some(script.on_vehicle_paint_job(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.paint_job),
            ))
        })
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnVehicleModArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    component: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleMod(args: *const EventArgs<OnVehicleModArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            Some(script.on_vehicle_mod(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.component),
            ))
        })
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnVehicleResprayArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    color1: *const i32,
    color2: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleRespray(
    args: *const EventArgs<OnVehicleResprayArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            Some(script.on_vehicle_respray(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.color1),
                (*args).value(|a| a.color2),
            ))
        })
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnEnterExitModShopArgs {
    player: *const *const std::ffi::c_void,
    enter_exit: *const i32,
    interior_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnEnterExitModShop(args: *const EventArgs<OnEnterExitModShopArgs>) {
    unsafe {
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
    }
}

#[repr(C)]
pub struct OnVehicleSpawnArgs {
    vehicle: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleSpawn(args: *const EventArgs<OnVehicleSpawnArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_vehicle_spawn(Vehicle::new((*args).value(|a| a.vehicle)));
            None
        });
    }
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnUnoccupiedVehicleUpdate(
    args: *const EventArgs<OnUnoccupiedVehicleUpdateArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            Some(script.on_unoccupied_vehicle_update(
                Vehicle::new((*args).value(|a| a.vehicle)),
                Player::new((*args).value(|a| a.player)),
                UnoccupiedVehicleUpdate {
                    seat: transmute((*args).value(|a| a.seat)),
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
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnTrailerUpdateArgs {
    player: *const *const std::ffi::c_void,
    trailer: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnTrailerUpdate(
    args: *const EventArgs<OnTrailerUpdateArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            Some(script.on_trailer_update(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.trailer)),
            ))
        })
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnVehicleSirenStateChangeArgs {
    player: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    siren_state: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnVehicleSirenStateChange(
    args: *const EventArgs<OnVehicleSirenStateChangeArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            Some(script.on_vehicle_siren_state_change(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                (*args).value(|a| a.siren_state),
            ))
        })
        .unwrap_or_default()
    }
}
