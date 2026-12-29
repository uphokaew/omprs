//! Inbound open.mp Custom Model event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};
use super::ModelDownloadType;
use num_traits::FromPrimitive;

#[repr(C)]
pub struct OnPlayerFinishedDownloadingArgs {
    player: *const *const std::ffi::c_void,
    vw: *const i32,
}

/// Forwards open.mp `OnPlayerFinishedDownloading` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerFinishedDownloading(
    args: *const EventArgs<OnPlayerFinishedDownloadingArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerFinishedDownloading", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_finished_downloading(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerRequestDownloadArgs {
    player: *const *const std::ffi::c_void,
    model_type: *const i32,
    checksum: *const i32,
}

/// Forwards open.mp `OnPlayerRequestDownload` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerRequestDownload(
    args: *const EventArgs<OnPlayerRequestDownloadArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerRequestDownload", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_request_download(
                Player::new((*args).value(|a| a.player)),
                ModelDownloadType::from_i32((*args).value(|a| a.model_type)).unwrap_or_default(),
                (*args).value(|a| a.checksum),
            ))
        })
        .unwrap_or(true)
    })
}
