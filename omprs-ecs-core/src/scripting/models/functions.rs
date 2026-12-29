//! Raw open.mp Custom Model C-API native bindings generated via `native!`.
//!
//! Symbol addresses are resolved at startup by `load_function!` and invoked
//! through the safe wrapper methods in the parent `models` module.

use crate::players::Player;
use omprs_ecs_macros::native;

native!(CustomModel_AddCharModel, baseid : i32, newid : i32, dff : str, texture_library : str, -> bool);
native!(CustomModel_AddSimpleModel, virtual_world : i32, baseid : i32, newid : i32, dff : str, texture_library : str, -> bool);
native!(CustomModel_AddSimpleModelTimed, virtual_world : i32, baseid : i32, newid : i32, dff : str, texture_library : str, time_on : i32, time_off : i32, -> bool);
native!(CustomModel_RedirectDownload, player : struct Player, url : str, -> bool);
native!(CustomModel_FindModelFileNameFromCRC, crc : i32, output : mut str, output_len : usize, -> i32);
native!(CustomModel_IsValid, model_id : i32, -> bool);
native!(CustomModel_GetPath, model_id : i32, dff_path : mut str, dff_path_len : usize, txd_path : mut str, txd_path_len : usize, -> bool);

#[doc(hidden)]
pub fn load_functions() {
    load_function!(CustomModel_AddCharModel);
    load_function!(CustomModel_AddSimpleModel);
    load_function!(CustomModel_AddSimpleModelTimed);
    load_function!(CustomModel_RedirectDownload);
    load_function!(CustomModel_FindModelFileNameFromCRC);
    load_function!(CustomModel_IsValid);
    load_function!(CustomModel_GetPath);
}
