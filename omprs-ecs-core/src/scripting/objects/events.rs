//! Inbound open.mp Object event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use super::{Object, ObjectAttachmentSlotData, ObjectEditResponse, PlayerObject};
use crate::{events::EventArgs, players::Player, runtime::each_module, types::vector::Vector3};
use num_traits::FromPrimitive;

#[repr(C)]
pub struct OnObjectMoveArgs {
    object: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnObjectMove` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnObjectMove(args: *const EventArgs<OnObjectMoveArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnObjectMove", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_object_moved(Object::new((*args).value(|a| a.object)));
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerObjectMoveArgs {
    player: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerObjectMove` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerObjectMove(args: *const EventArgs<OnPlayerObjectMoveArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerObjectMove", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_object_moved(
                Player::new((*args).value(|a| a.player)),
                PlayerObject::new(
                    (*args).value(|a| a.object),
                    Player::new((*args).value(|a| a.player)),
                ),
            );
            None
        });
    })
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

/// Forwards open.mp `OnPlayerEditObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEditObject(args: *const EventArgs<OnPlayerEditObjectArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEditObject", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_edit_object(
                Player::new((*args).value(|a| a.player)),
                Object::new((*args).value(|a| a.object)),
                ObjectEditResponse::from_i32((*args).value(|a| a.response)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
                Vector3::new(
                    (*args).value(|a| a.rotation_x),
                    (*args).value(|a| a.rotation_y),
                    (*args).value(|a| a.rotation_z),
                ),
            );
            None
        });
    })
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

/// Forwards open.mp `OnPlayerEditAttachedObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEditAttachedObject(
    args: *const EventArgs<OnPlayerEditAttachedObjectArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEditAttachedObject", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_edit_attached_object(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.index),
                (*args).value(|a| a.saved),
                ObjectAttachmentSlotData {
                    model: (*args).value(|a| a.model),
                    bone: (*args).value(|a| a.bone),
                    offset: Vector3::new(
                        (*args).value(|a| a.offset_x),
                        (*args).value(|a| a.offset_y),
                        (*args).value(|a| a.offset_z),
                    ),
                    rotation: Vector3::new(
                        (*args).value(|a| a.rotation_x),
                        (*args).value(|a| a.rotation_y),
                        (*args).value(|a| a.rotation_z),
                    ),
                    scale: Vector3::new(
                        (*args).value(|a| a.scale_x),
                        (*args).value(|a| a.scale_y),
                        (*args).value(|a| a.scale_z),
                    ),
                    ..Default::default()
                },
            );
            None
        });
    })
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

/// Forwards open.mp `OnPlayerSelectObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerSelectObject(
    args: *const EventArgs<OnPlayerSelectObjectArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerSelectObject", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_select_object(
                Player::new((*args).value(|a| a.player)),
                Object::new((*args).value(|a| a.object)),
                (*args).value(|a| a.model),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            );
            None
        });
    })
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

/// Forwards open.mp `OnPlayerEditPlayerObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerEditPlayerObject(
    args: *const EventArgs<OnPlayerEditPlayerObjectArgs>,
) {
    // SAFETY: Caller (open.mp C-API) passes valid `EventArgs` or null.
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerEditPlayerObject", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            let player = Player::new((*args).value(|a| a.player));
            script.on_player_object_edited(
                player,
                PlayerObject::new((*args).value(|a| a.object), player),
                ObjectEditResponse::from_i32((*args).value(|a| a.response)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
                Vector3::new(
                    (*args).value(|a| a.rotation_x),
                    (*args).value(|a| a.rotation_y),
                    (*args).value(|a| a.rotation_z),
                ),
            );
            None
        });
    })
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

/// Forwards open.mp `OnPlayerSelectPlayerObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerSelectPlayerObject(
    args: *const EventArgs<OnPlayerSelectPlayerObjectArgs>,
) {
    // SAFETY: Caller (open.mp C-API) passes valid `EventArgs` or null.
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerSelectPlayerObject", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            let player = Player::new((*args).value(|a| a.player));
            script.on_player_object_selected(
                player,
                PlayerObject::new((*args).value(|a| a.object), player),
                (*args).value(|a| a.model),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            );
            None
        });
    })
}
