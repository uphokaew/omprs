//! Implementation of the `#[omprs_ecs::main]` attribute macro.
//!
//! Translates optional component metadata (`name`, `version`) and the annotated user function
//! into the unmangled C-ABI symbols required when open.mp loads a component shared library.

use proc_macro::{Span, TokenStream};
use quote::quote;
use syn::{
    ExprTuple, Ident, ItemFn, Lit, LitStr, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

/// Parsed key-value arguments passed to `#[omprs_ecs::main(...)]`.
///
/// Both fields are optional; defaults are applied in [`create_main`].
struct EntryArgs {
    /// Optional component name literal (e.g. `name = "My Gamemode"`).
    name: Option<Lit>,
    /// Optional 4-element version tuple (e.g. `version = (1, 0, 0, 0)`).
    version: Option<ExprTuple>,
}

/// Parses comma-separated `name = ...` and `version = (...)` entries.
///
/// Unknown keys return a compile-time `syn::Error` pointing at the offending identifier.
impl Parse for EntryArgs {
    fn parse(input: ParseStream) -> Result<Self, syn::Error> {
        let mut name: Option<Lit> = None;
        let mut version: Option<ExprTuple> = None;

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            let _: Token![=] = input.parse()?;

            if key == "name" {
                name = Some(input.parse()?);
            } else if key == "version" {
                version = Some(input.parse()?);
            } else {
                return Err(syn::Error::new(key.span(), "expected `name` or `version`"));
            }

            if !input.is_empty() {
                let _: Token![,] = input.parse()?;
            }
        }

        Ok(EntryArgs { name, version })
    }
}

/// Expands `#[omprs_ecs::main]` into the user function plus open.mp C-ABI entry symbols.
///
/// Emitted symbols:
/// - `onReady`: invoked by open.mp once all components are ready; calls the annotated function.
/// - `onReset`: invoked on gamemode reset (currently a no-op hook).
/// - `onFree`: invoked before component unload (currently a no-op hook).
/// - `ComponentEntryPoint`: initializes the C-API table via `omprs_ecs::init_functions()`, builds
///   a NUL-terminated component name, and registers the component via `omprs_ecs::Component_Create`.
///
/// If C-API initialization fails, `Component_Create` is missing, or the component name contains
/// an interior NUL byte, `ComponentEntryPoint` logs the error to `stderr` and returns null so
/// the server aborts loading cleanly instead of unwinding across FFI.
pub fn create_main(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as EntryArgs);

    let component_name = args
        .name
        .unwrap_or_else(|| Lit::Str(LitStr::new("OMPRS-ECS Gamemode", Span::call_site().into())));

    let component_version = args
        .version
        .map_or_else(|| quote!((0, 0, 0, 1)), |v| quote!(#v));

    let sig = parse_macro_input!(input as ItemFn);
    let function_name = sig.clone().sig.ident;

    let code = quote! {
        #sig

        #[unsafe(no_mangle)]
        extern "C" fn onReady() {
            let _ = #function_name();
        }

        #[unsafe(no_mangle)]
        extern "C" fn onReset() {}

        #[unsafe(no_mangle)]
        extern "C" fn onFree() {}

        #[unsafe(no_mangle)]
        unsafe extern "C" fn ComponentEntryPoint() -> *const std::ffi::c_void {
            if let Err(e) = omprs_ecs::init_functions() {
                // C-API lookup failed; log and return null to abort component loading cleanly.
                eprintln!("[omprs-ecs] Fatal: {e}");
                return std::ptr::null();
            }
            let Some(&create_fn) = omprs_ecs::Component_Create.get() else {
                return std::ptr::null();
            };

            let component_name_cstr = match std::ffi::CString::new(#component_name) {
                Ok(cstr) => cstr,
                Err(e) => {
                    eprintln!("[omprs-ecs] Fatal: component name contains interior NUL byte: {e}");
                    return std::ptr::null();
                }
            };

            let component = create_fn(
                omprs_ecs::gen_uid(),
                component_name_cstr.as_ptr(),
                omprs_ecs::ComponentVersion {
                    major: #component_version.0,
                    minor: #component_version.1,
                    patch: #component_version.2,
                    prerel: #component_version.3,
                },
                onReady as *const std::ffi::c_void,
                onReset as *const std::ffi::c_void,
                onFree as *const std::ffi::c_void,
            );

            component
        }
    };
    code.into()
}

#[cfg(test)]
mod tests {
    use super::EntryArgs;

    #[test]
    fn entry_args_parses_name_and_version() {
        let parsed: EntryArgs = syn::parse_str(r#"name = "Test Mode", version = (1, 2, 3, 4)"#)
            .expect("should parse valid EntryArgs");
        assert!(parsed.name.is_some());
        assert!(parsed.version.is_some());
    }

    #[test]
    fn entry_args_parses_name_only_with_trailing_comma() {
        let parsed: EntryArgs =
            syn::parse_str(r#"name = "Solo Mode","#).expect("should parse trailing comma");
        assert!(parsed.name.is_some());
        assert!(parsed.version.is_none());
    }

    #[test]
    fn entry_args_parses_version_only() {
        let parsed: EntryArgs =
            syn::parse_str("version = (2, 1, 0, 0)").expect("should parse version-only EntryArgs");
        assert!(parsed.name.is_none());
        assert!(parsed.version.is_some());
    }

    #[test]
    fn entry_args_allows_empty_input() {
        let parsed: EntryArgs = syn::parse_str("").expect("should parse empty EntryArgs");
        assert!(parsed.name.is_none());
        assert!(parsed.version.is_none());
    }

    #[test]
    fn entry_args_rejects_unknown_key() {
        let err = syn::parse_str::<EntryArgs>(r#"unknown = "value""#);
        assert!(err.is_err());
    }

    #[test]
    fn entry_args_rejects_missing_equals() {
        let err = syn::parse_str::<EntryArgs>(r#"name "Missing Equals""#);
        assert!(err.is_err());
    }

    #[test]
    fn entry_args_rejects_non_tuple_version() {
        let err = syn::parse_str::<EntryArgs>(r#"version = "1.0.0""#);
        assert!(err.is_err());
    }
}
