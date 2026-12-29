//! Implementation of the `native!` procedural macro.
//!
//! Generates:
//! 1. A hidden `pub(crate) static OMPRS_ECS_<name>: AtomicUsize` slot populated at runtime by
//!    `load_function!` in `omprs-ecs-core` (`Ordering::Release`).
//! 2. A public Rust wrapper function `pub fn <name>(...)` that loads the pointer with
//!    `Ordering::Acquire`, guards against unloaded (`0`) addresses, converts Rust parameters
//!    to open.mp C-API types, and marshals output strings and opaque entity handles back.

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Ident, Token, Type,
    parse::{Parse, ParseStream},
    parse_macro_input, token,
};

/// Parsed specification of an open.mp C-API native function.
#[derive(Clone)]
pub(crate) struct CreateNative {
    /// Function identifier matching the exported open.mp C-API symbol name.
    pub(crate) name: Ident,
    /// Ordered list of Rust-side parameters (including any `*_len` sizing helpers).
    pub(crate) params: Vec<NativeParam>,
    /// Optional return type paired with an `is_struct` flag (`true` for `-> struct Type`).
    pub(crate) return_type: Option<(Type, bool)>,
}

/// Parsed metadata for a single parameter in a `native!` declaration.
#[derive(Clone)]
pub(crate) struct NativeParam {
    /// Parameter identifier.
    pub(crate) name: Ident,
    /// Type identifier (e.g. `i32`, `str`, `Player`).
    pub(crate) ty: Ident,
    /// `true` when prefixed with `mut` (passed as `&mut` on Rust side, `*mut` or buffer in C-API).
    pub(crate) is_mut: bool,
    /// `true` when prefixed with `struct` (opaque open.mp handle passed via `.get_handle()`).
    pub(crate) is_struct: bool,
}

/// Parses a `native!` declaration of the form:
/// `<name>(, <param>: [mut] [struct] <Type>)*(, -> [struct] <ReturnType>)?`.
impl Parse for CreateNative {
    fn parse(input: ParseStream) -> Result<Self, syn::Error> {
        let name: Ident = input.parse()?;
        let mut params = Vec::new();
        let mut return_type = None;

        while !input.is_empty() {
            let _: Token![,] = input.parse()?;

            if input.peek(token::RArrow) {
                let _: token::RArrow = input.parse()?;
                let is_struct = input.peek(token::Struct);
                if is_struct {
                    let _: token::Struct = input.parse()?;
                }
                return_type = Some((input.parse()?, is_struct));
            } else {
                let param_name: Ident = input.parse()?;
                let _: Token![:] = input.parse()?;
                let is_mut = input.peek(token::Mut);

                if is_mut {
                    let _: token::Mut = input.parse()?;
                }

                let is_struct = input.peek(token::Struct);
                if is_struct {
                    let _: token::Struct = input.parse()?;
                }

                let param_type: Ident = input.parse()?;
                params.push(NativeParam {
                    name: param_name,
                    ty: param_type,
                    is_mut,
                    is_struct,
                });
            }
        }
        Ok(CreateNative {
            name,
            params,
            return_type,
        })
    }
}

/// Entry point for the `native!` procedural macro.
///
/// Parses the input token stream into [`CreateNative`] and delegates code generation to
/// [`generate_native_wrapper`].
pub fn create_native(input: TokenStream) -> TokenStream {
    let native = parse_macro_input!(input as CreateNative);
    let generated = generate_native_wrapper(&native);
    generated.into()
}

/// Generates both the backing `AtomicUsize` symbol slot and the public Rust wrapper function.
///
/// # C-API ABI Mapping Rules
///
/// - **Parameters ending in `_len`**: kept in the Rust signature solely to size the matching
///   `mut str` buffer (`<param>_len`), and intentionally omitted from the C-API signature.
/// - **`mut str`**: allocates a `SmallVec<[c_char; 1024]>` sized `checked_add(1)` for the NUL
///   terminator, then passes either:
///   - `*mut StringBuffer` for the five C-API functions expecting a capacity-tagged buffer:
///     `Player_GetNetworkStats`, `Player_NetStatsGetIpPort`, `Player_GetIp`,
///     `Core_NetworkStats`, and `Config_GetAsString`.
///   - `*mut StringView` for all other `mut str` parameters.
///
///   After the C-API call returns, the decoded string is written back into `*<param>`.
/// - **`mut <T>`**: exposed as `&mut T` in Rust and forwarded as `*mut T` to C.
/// - **`struct <T>`**: exposed as `&T` in Rust and forwarded via `param.get_handle()` as
///   `*const c_void`.
/// - **`str`**: exposed as `&str` in Rust and encoded to a NUL-terminated C string via
///   `types::stringview::encode_to_cstring`.
/// - **Primitive / scalar `<T>`**: passed through by value unchanged.
pub(crate) fn generate_native_wrapper(native: &CreateNative) -> proc_macro2::TokenStream {
    let name = &native.name;
    let orig_name = Ident::new(&format!("OMPRS_ECS_{name}"), name.span());
    let return_type = &native.return_type;
    let mut param_list = Vec::new();
    let mut orig_param_list = Vec::new();
    let mut orig_arg_list = Vec::new();
    let mut address_decl_stmts = Vec::new();
    let mut string_conversion_stmts = Vec::new();
    let mut mutate_stmts = Vec::new();
    for param in &native.params {
        let p_name = &param.name;
        let p_type = &param.ty;
        // Sizing helpers only feed the Rust-side buffer allocation for `mut str` outputs.
        if p_name.to_string().ends_with("_len") {
            param_list.push(quote!(# p_name : # p_type,));
            continue;
        }
        if param.is_mut {
            if p_type == "str" {
                param_list.push(quote!(# p_name : & mut String,));
                let addr_var_name = Ident::new(&format!("addr_{p_name}"), p_name.span());
                let addr_len = Ident::new(&format!("{p_name}_len"), p_name.span());
                let addr_buf = Ident::new(&format!("{p_name}_buf"), p_name.span());

                // These open.mp C-API functions require a `StringBuffer` (with `capacity`/`len`)
                // instead of a plain `StringView` output parameter.
                let name_str = name.to_string();
                let use_string_buffer = name_str == "Player_GetNetworkStats"
                    || name_str == "Player_NetStatsGetIpPort"
                    || name_str == "Player_GetIp"
                    || name_str == "Core_NetworkStats"
                    || name_str == "Config_GetAsString";

                if use_string_buffer {
                    address_decl_stmts.push(quote!(
                        let __buf_len = (# addr_len).checked_add(1).expect("buffer length overflow");
                        let __buf_cap = u32::try_from(__buf_len).expect("buffer length exceeds u32::MAX");
                        let mut # addr_buf : crate ::smallvec::SmallVec <
                        [std::ffi::c_char; 1024] > = crate ::smallvec::smallvec![0 as
                        std::ffi::c_char; __buf_len];
                        let mut # addr_var_name = crate ::types::stringview::StringBuffer {
                            capacity: __buf_cap,
                            len: 0,
                            data: # addr_buf.as_mut_ptr(),
                        };
                    ));
                    orig_arg_list.push(quote!(& mut # addr_var_name,));
                    mutate_stmts.push(quote!(*# p_name = # addr_var_name.get_data();));
                    orig_param_list
                        .push(quote!(# p_name : * mut crate ::types::stringview::StringBuffer,));
                } else {
                    address_decl_stmts.push(quote!(
                        let __buf_len = (# addr_len).checked_add(1).expect("buffer length overflow");
                        let mut # addr_buf : crate ::smallvec::SmallVec <
                        [std::ffi::c_char; 1024] > = crate ::smallvec::smallvec![0 as
                        std::ffi::c_char; __buf_len];
                        let mut # addr_var_name = crate ::types::stringview::StringView::new(# addr_buf
                        .as_mut_ptr(), __buf_len);
                    ));
                    orig_arg_list.push(quote!(& mut # addr_var_name,));
                    mutate_stmts.push(quote!(*# p_name = # addr_var_name.get_data();));
                    orig_param_list
                        .push(quote!(# p_name : * mut crate ::types::stringview::StringView,));
                }
            } else {
                param_list.push(quote!(# p_name : & mut # p_type,));
                orig_arg_list.push(quote!(# p_name,));
                orig_param_list.push(quote!(# p_name : * mut # p_type,));
            }
        } else if param.is_struct {
            param_list.push(quote!(# p_name : &# p_type,));
            orig_arg_list.push(quote!(# p_name.get_handle(),));
            orig_param_list.push(quote!(# p_name : * const std::ffi::c_void,));
        } else if p_type == "str" {
            let string_ident = Ident::new(&format!("{p_name}_cstring"), p_name.span());
            string_conversion_stmts.push(quote!(
                let # string_ident = crate
                ::types::stringview::encode_to_cstring(# p_name);
            ));
            orig_arg_list.push(quote!(# string_ident.as_ptr(),));
            param_list.push(quote!(# p_name : &# p_type,));
            orig_param_list.push(quote!(# p_name : * const std::ffi::c_char,));
        } else {
            param_list.push(quote!(# p_name : # p_type,));
            orig_arg_list.push(quote!(# p_name,));
            orig_param_list.push(quote!(# p_name : # p_type,));
        }
    }

    let decl_address_var = build_address_variable(&orig_name, &orig_param_list, return_type);
    let user_func = build_user_function(
        name,
        &orig_name,
        &param_list,
        &orig_param_list,
        &orig_arg_list,
        return_type,
        &address_decl_stmts,
        &string_conversion_stmts,
        &mutate_stmts,
    );

    quote!(# decl_address_var # user_func)
}

/// Emits the hidden `pub(crate) static AtomicUsize` storing the resolved C-API address.
///
/// Using `AtomicUsize` (paired with `Ordering::Release` in `load_function!` and
/// `Ordering::Acquire` in [`build_user_function`]) avoids `static mut` data races.
/// A value of `0` means the symbol has not been loaded (or is optional/absent on the server).
fn build_address_variable(
    orig_name: &Ident,
    _orig_param_list: &[proc_macro2::TokenStream],
    _return_type: &Option<(Type, bool)>,
) -> proc_macro2::TokenStream {
    quote!(
        #[doc(hidden)]
        pub(crate) static # orig_name : std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);
    )
}

/// Emits the public Rust wrapper function that checks the symbol slot and dispatches via C ABI.
///
/// When the loaded function address is `0`:
/// - `-> struct T` returns `None`.
/// - `-> T` returns `Default::default()`.
/// - void returns `()` immediately.
///
/// For per-player entity return types (`PlayerObject`, `PlayerTextDraw`, `PlayerTextLabel`),
/// the constructor receives `*player` so the returned wrapper remains bound to its owning player.
fn build_user_function(
    name: &Ident,
    orig_name: &Ident,
    param_list: &[proc_macro2::TokenStream],
    orig_param_list: &[proc_macro2::TokenStream],
    orig_arg_list: &[proc_macro2::TokenStream],
    return_type: &Option<(Type, bool)>,
    address_decl_stmts: &[proc_macro2::TokenStream],
    string_conversion_stmts: &[proc_macro2::TokenStream],
    mutate_stmts: &[proc_macro2::TokenStream],
) -> proc_macro2::TokenStream {
    let call_stmt = match return_type {
        Some((_, is_struct)) if *is_struct => {
            quote!(
                let __addr = # orig_name .load(::std::sync::atomic::Ordering::Acquire);
                if __addr == 0 { return None; }
                let func: unsafe extern "C" fn(# (# orig_param_list) *) -> *const std::ffi::c_void =
                    unsafe { ::std::mem::transmute(__addr) };
                let ret_val = unsafe { func(# (# orig_arg_list) *) };
            )
        }
        Some(_) => {
            quote!(
                let __addr = # orig_name .load(::std::sync::atomic::Ordering::Acquire);
                if __addr == 0 { return Default::default(); }
                let func: unsafe extern "C" fn(# (# orig_param_list) *) -> _ =
                    unsafe { ::std::mem::transmute(__addr) };
                let ret_val = unsafe { func(# (# orig_arg_list) *) };
            )
        }
        None => {
            quote!(
                let __addr = # orig_name .load(::std::sync::atomic::Ordering::Acquire);
                if __addr == 0 { return; }
                let func: unsafe extern "C" fn(# (# orig_param_list) *) =
                    unsafe { ::std::mem::transmute(__addr) };
                let ret_val = unsafe { func(# (# orig_arg_list) *) };
            )
        }
    };
    let mut body = Vec::new();
    body.extend(address_decl_stmts.iter().cloned());
    body.extend(string_conversion_stmts.iter().cloned());
    body.push(call_stmt);
    body.extend(mutate_stmts.iter().cloned());
    if let Some((r_type, is_struct)) = return_type {
        if *is_struct {
            let r_str = r_type.to_token_stream().to_string();
            // Per-player handles require the owning `player` parameter at construction time.
            let return_expr = if r_str == "PlayerObject"
                || r_str == "PlayerTextDraw"
                || r_str == "PlayerTextLabel"
            {
                quote!(Some(# r_type::new(ret_val, * player)))
            } else {
                quote!(Some(# r_type::new(ret_val)))
            };
            body.push(quote!(if ret_val.is_null() { None } else { # return_expr }));
            quote!(
                pub fn # name(# (# param_list) *) -> Option <# r_type > { # (# body) * }
            )
        } else {
            body.push(quote!(ret_val));
            quote!(pub fn # name(# (# param_list) *) -> # r_type { # (# body) * })
        }
    } else {
        quote!(pub fn # name(# (# param_list) *) { # (# body) * })
    }
}

#[cfg(test)]
mod tests {
    use super::{CreateNative, generate_native_wrapper};

    #[test]
    fn create_native_parses_struct_mut_and_return_type() {
        let parsed: CreateNative =
            syn::parse_str("Player_GetName, player: struct Player, name: mut str, size: usize, -> i32")
                .expect("should parse native signature");
        assert_eq!(parsed.name.to_string(), "Player_GetName");
        assert_eq!(parsed.params.len(), 3);
        assert!(parsed.params[0].is_struct);
        assert!(!parsed.params[0].is_mut);
        assert!(parsed.params[1].is_mut);
        assert_eq!(parsed.params[1].ty.to_string(), "str");
        assert!(parsed.return_type.is_some());
        assert!(!parsed.return_type.as_ref().expect("return_type").1);
    }

    #[test]
    fn create_native_parses_void_no_params() {
        let parsed: CreateNative = syn::parse_str("Core_Stop").expect("should parse void native");
        assert_eq!(parsed.name.to_string(), "Core_Stop");
        assert!(parsed.params.is_empty());
        assert!(parsed.return_type.is_none());
    }

    #[test]
    fn create_native_parses_struct_return_type() {
        let parsed: CreateNative =
            syn::parse_str("Player_FromID, id: i32, -> struct Player")
                .expect("should parse struct-returning native");
        assert!(parsed.return_type.expect("return_type").1);
    }

    #[test]
    fn generate_native_wrapper_emits_string_buffer_for_allowlisted_capi() {
        let parsed: CreateNative = syn::parse_str(
            "Config_GetAsString, cvar: str, output: mut str, output_len: usize, -> i32",
        )
        .expect("should parse Config_GetAsString");
        let output = generate_native_wrapper(&parsed).to_string();
        assert!(output.contains("OMPRS_ECS_Config_GetAsString"));
        assert!(output.contains("pub fn Config_GetAsString"));
        assert!(output.contains("StringBuffer"));
        assert!(output.contains("checked_add"));
        assert!(output.contains("try_from"));
        assert!(output.contains("encode_to_cstring"));
        assert!(!output.contains("output_len : *"));
    }

    #[test]
    fn generate_native_wrapper_emits_string_view_for_standard_mut_str() {
        let parsed: CreateNative = syn::parse_str(
            "Player_GetName, player: struct Player, name: mut str, name_len: usize, -> i32",
        )
        .expect("should parse Player_GetName");
        let output = generate_native_wrapper(&parsed).to_string();
        assert!(output.contains("StringView :: new"));
        assert!(!output.contains("StringBuffer"));
        assert!(output.contains("player . get_handle ()"));
        assert!(output.contains("Default :: default ()"));
        assert!(output.contains("Ordering :: Acquire"));
    }

    #[test]
    fn generate_native_wrapper_binds_owner_for_player_scoped_struct_returns() {
        let parsed: CreateNative =
            syn::parse_str("PlayerTextDraw_Create, player: struct Player, -> struct PlayerTextDraw")
                .expect("should parse PlayerTextDraw_Create");
        let output = generate_native_wrapper(&parsed).to_string();
        assert!(output.contains("PlayerTextDraw :: new (ret_val , * player)"));
        assert!(output.contains("if __addr == 0 { return None ; }"));
        assert!(output.contains("if ret_val . is_null () { None }"));
    }

    #[test]
    fn generate_native_wrapper_omits_owner_for_global_struct_returns() {
        let parsed: CreateNative =
            syn::parse_str("Vehicle_FromID, id: i32, -> struct Vehicle")
                .expect("should parse Vehicle_FromID");
        let output = generate_native_wrapper(&parsed).to_string();
        assert!(output.contains("Vehicle :: new (ret_val)"));
        assert!(!output.contains("* player"));
    }

    #[test]
    fn generate_native_wrapper_void_returns_early_when_unloaded() {
        let parsed: CreateNative = syn::parse_str("Core_Stop").expect("should parse Core_Stop");
        let output = generate_native_wrapper(&parsed).to_string();
        assert!(output.contains("if __addr == 0 { return ; }"));
        assert!(output.contains("pub fn Core_Stop ()"));
    }

    #[test]
    fn create_native_rejects_missing_colon() {
        let err = syn::parse_str::<CreateNative>("Player_GetName, player struct Player");
        assert!(err.is_err());
    }
}
