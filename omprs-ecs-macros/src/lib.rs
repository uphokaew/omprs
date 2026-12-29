//! Procedural macros for building open.mp gamemodes in Rust.
//!
//! This crate provides two code-generation macros used by `omprs-ecs` and `omprs-ecs-core`:
//!
//! - [`main`] — generates the exported C-ABI entry point and lifecycle callbacks
//!   (`ComponentEntryPoint`, `onReady`, `onReset`, `onFree`) expected by the open.mp server.
//! - [`native!`] — generates a safe-to-call Rust wrapper and atomic function-pointer slot
//!   for an open.mp C-API native function.

#![allow(clippy::too_many_arguments)]

use proc_macro::TokenStream;

mod entrypoint;
mod natives;

/// Generates the open.mp component entry point and lifecycle callbacks for a gamemode.
///
/// Place this attribute on your gamemode initialization function. It exports the four
/// unmangled C-ABI symbols required by the open.mp loader:
/// `ComponentEntryPoint`, `onReady`, `onReset`, and `onFree`.
///
/// # Arguments
///
/// - `name = "..."` *(optional)* — Component display name registered with open.mp.
///   Defaults to `"OMPRS-ECS Gamemode"`. Must not contain interior NUL bytes.
/// - `version = (major, minor, patch, prerel)` *(optional)* — Semantic version tuple
///   converted into `omprs_ecs::ComponentVersion`. Defaults to `(0, 0, 0, 1)`.
///
/// # Examples
///
/// ```ignore
/// #[omprs_ecs::main(name = "My Gamemode", version = (1, 0, 0, 0))]
/// fn main() {
///     omprs_ecs::register_app(my_app);
/// }
/// ```
#[proc_macro_attribute]
pub fn main(args: TokenStream, input: TokenStream) -> TokenStream {
    entrypoint::create_main(args, input)
}

/// Generates a Rust wrapper and backing `AtomicUsize` slot for an open.mp C-API function.
///
/// This macro is designed to pair with `load_function!` in `omprs-ecs-core`, which resolves the
/// raw C-API symbol address at startup and stores it in the generated `OMPRS_ECS_<name>` static
/// using `Ordering::Release`.
///
/// Supported parameter modifiers:
/// - `str` — immutable UTF-8/encoded string slice, converted to a NUL-terminated C string.
/// - `mut str` — output string written into a `&mut String`; requires a matching `<param>_len`
///   parameter that sizes the stack/heap `SmallVec` buffer and is omitted from the C-API call.
/// - `struct <Type>` — opaque open.mp entity wrapper passed via `.get_handle()`.
/// - `mut <Type>` — mutable pointer passed through to the C-API.
///
/// Return types:
/// - Omitted (`()`) — void C-API call; no-op when the symbol address is `0`.
/// - `-> <Type>` — value return; returns `Default::default()` when the symbol address is `0`.
/// - `-> struct <Type>` — opaque handle return wrapped in `Option<Type>`; returns `None` when
///   the symbol address is `0` or the returned pointer is null.
///
/// Note that this macro only binds **outbound C-API functions**. Inbound server callbacks
/// (events) are registered separately via `add_handler!` in `omprs-ecs-core`.
///
/// # Examples
///
/// ```ignore
/// native!(Player_GetName, player: struct Player, name: mut str, name_len: usize, -> i32);
/// native!(Core_Stop);
/// native!(Player_FromID, id: i32, -> struct Player);
/// ```
#[proc_macro]
pub fn native(args: TokenStream) -> TokenStream {
    natives::create_native(args)
}
