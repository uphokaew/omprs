#![allow(clippy::all)]
use std::mem::transmute;

use crate::{events::EventArgs, players::Player, runtime::each_module, types::vector::Vector3};

use super::{Object, ObjectAttachmentSlotData, PlayerObject};

#[repr(C)]
pub struct OnObjectMoveArgs {
    object: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnObjectMove(args: *const EventArgs<OnObjectMoveArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_object_moved(Object::new(
                /* *(*(*args).list).object */ (*args).value(|a| a.object),
            ));
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerObjectMoveArgs {
    player: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerObjectMove(args: *const EventArgs<OnPlayerObjectMoveArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_object_moved(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                PlayerObject::new(
                    /* *(*(*args).list).object */ (*args).value(|a| a.object),
                    Player::new(
                        /* *(*(*args).list).player */ (*args).value(|a| a.player),
                    ),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerEditObjectArgs {
    player: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
    response: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
    rotation_x: *const f32,
    rotation_y: *const f32,
    rotation_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerEditObject(args: *const EventArgs<OnPlayerEditObjectArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_edit_object(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Object::new(
                    /* *(*(*args).list).object */ (*args).value(|a| a.object),
                ),
                transmute(
                    /* *(*(*args).list).response */ (*args).value(|a| a.response),
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
                Vector3::new(
                    /* *(*(*args).list).rotation_x */ (*args).value(|a| a.rotation_x),
                    /* *(*(*args).list).rotation_y */ (*args).value(|a| a.rotation_y),
                    /* *(*(*args).list).rotation_z */ (*args).value(|a| a.rotation_z),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerEditPlayerObjectArgs {
    player: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
    response: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
    rotation_x: *const f32,
    rotation_y: *const f32,
    rotation_z: *const f32,
}

#[repr(C)]
pub struct OnPlayerEditAttachedObjectArgs {
    player: *const *const std::ffi::c_void,
    saved: *const bool,
    index: *const i32,
    model: *const i32,
    bone: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
    rotation_x: *const f32,
    rotation_y: *const f32,
    rotation_z: *const f32,
    scale_x: *const f32,
    scale_y: *const f32,
    scale_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerEditAttachedObject(
    args: *const EventArgs<OnPlayerEditAttachedObjectArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_edit_attached_object(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).index */ (*args).value(|a| a.index),
                /* *(*(*args).list).saved */ (*args).value(|a| a.saved),
                ObjectAttachmentSlotData {
                model: /* *(*(*args).list).model */ (*args).value(|a| a.model),
                bone: /* *(*(*args).list).bone */ (*args).value(|a| a.bone),
                offset: Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
                rotation: Vector3::new(
                    /* *(*(*args).list).rotation_x */ (*args).value(|a| a.rotation_x),
                    /* *(*(*args).list).rotation_y */ (*args).value(|a| a.rotation_y),
                    /* *(*(*args).list).rotation_z */ (*args).value(|a| a.rotation_z),
                ),
                scale: Vector3::new(
                    /* *(*(*args).list).scale_x */ (*args).value(|a| a.scale_x),
                    /* *(*(*args).list).scale_y */ (*args).value(|a| a.scale_y),
                    /* *(*(*args).list).scale_z */ (*args).value(|a| a.scale_z),
                ),
                ..Default::default()
            },
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerSelectObjectArgs {
    player: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
    model: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerSelectObject(
    args: *const EventArgs<OnPlayerSelectObjectArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_select_object(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Object::new(
                    /* *(*(*args).list).object */ (*args).value(|a| a.object),
                ),
                /* *(*(*args).list).model */ (*args).value(|a| a.model),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerSelectPlayerObjectArgs {
    player: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
    model: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}
