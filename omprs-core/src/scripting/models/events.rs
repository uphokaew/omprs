#![allow(clippy::all)]
use crate::{events::EventArgs, players::Player, runtime::each_module};
use std::mem::transmute;

#[repr(C)]
pub struct OnPlayerFinishedDownloadingArgs {
    player: *const *const std::ffi::c_void,
    vw: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerFinishedDownloading(
    args: *const EventArgs<OnPlayerFinishedDownloadingArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_finished_downloading(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            ));
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerRequestDownloadArgs {
    player: *const *const std::ffi::c_void,
    model_type: *const i32,
    checksum: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerRequestDownload(
    args: *const EventArgs<OnPlayerRequestDownloadArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_request_download(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                transmute(
                    /* *(*(*args).list).model_type */ (*args).value(|a| a.model_type),
                ),
                /* *(*(*args).list).checksum */ (*args).value(|a| a.checksum),
            );
            None
        });
    }
}
