//! Raw open.mp Dialog C-API native bindings generated via `native!`.
//!
//! Symbol addresses are resolved at startup by `load_function!` and invoked
//! through the safe wrapper methods in the parent `dialogs` module.

use crate::players::Player;
use omprs_ecs_macros::native;

native!(Dialog_Show, player : struct Player, dialog : i32, style : i32, title : str, body : str, button1 : str, button2 : str, -> bool);
native!(Dialog_Hide, player : struct Player, -> bool);

#[doc(hidden)]
pub fn load_functions() {
    load_function!(Dialog_Show);
    load_function!(Dialog_Hide);
}
