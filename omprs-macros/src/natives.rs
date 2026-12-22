use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Ident, Token, Type,
    parse::{Parse, ParseStream},
    parse_macro_input, token,
};

/// โครงสร้างสำหรับเก็บข้อมูลของเนทีฟฟังก์ชัน (Native Function) ที่จะถูกสร้างขึ้นผ่านมาโคร
/// ประกอบไปด้วย ชื่อฟังก์ชัน (`name`), รายการพารามิเตอร์ (`params`), และชนิดข้อมูลคืนค่า (`return_type`)
#[derive(Clone)]
pub(crate) struct CreateNative {
    pub(crate) name: Ident,
    pub(crate) params: Vec<NativeParam>,
    pub(crate) return_type: Option<(Type, bool)>,
}

/// โครงสร้างย่อยสำหรับอธิบายพารามิเตอร์แต่ละตัวของเนทีฟฟังก์ชัน
/// พร้อมระบุธง (flags) เพื่อใช้เป็นคุณลักษณะ เช่น การแก้ไขค่าด้วย reference (`is_mut`) หรือเป็น object จำเพาะ (`is_struct`)
#[derive(Clone)]
pub(crate) struct NativeParam {
    pub(crate) name: Ident,
    pub(crate) ty: Ident,
    pub(crate) is_mut: bool,
    pub(crate) is_struct: bool,
}

/// ติดตั้งกลไกการกระจาย (Parse) ให้กับ `CreateNative`
/// เพื่อแปลงกระแส `TokenStream` ดิบๆ ให้ออกมาเป็นโครงสร้างข้อมูลที่มีแบบแผน ชัดเจน ต่อการนำไปใช้งานต่อ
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
/// จุดเริ่มต้นของมาโคร `native!` (โค้ดฝั่ง User จะเห็นเป็นคำสั่ง `native!`)
///
/// **หน้าที่หลัก:**
/// สร้างฟังก์ชันห่อหุ้ม (Rust Wrapper) ที่เรียกใช้งาน FFI Pointer ให้ปลอดภัยและพิมพ์ง่ายขึ้น
///
/// **ความสัมพันธ์กับมาโครอื่น:**
/// - มาโครนี้ต้องทำงานร่วมกันกับ `load_function!` ที่อยู่ในฝั่ง `omprs-core` เสมอ
/// - ลำดับการทำงานคือ:
///   1. ผู้ใช้รันเซิร์ฟเวอร์ `load_function!(GivePlayerWeapon)` ภายใต้สโคปตอนเริ่มระบบ เพื่อดึง Pointer ของคำสั่งนี้มาจาก C++
///   2. มาโคร `native!` ตัวนี้จะสร้างฟังก์ชัน Rust ชื่อ `GivePlayerWeapon` ขึ้นมาครอบ Pointer นั้นอีกที
///   3. เมื่อผู้พัฒนาเรียกใช้ `GivePlayerWeapon(player, weapon, ammo)` มันจะมุดไปรันที่ Pointer นั้นอย่างปลอดภัย
///
/// **คำเตือนลดความสับสน:**
/// ฟังก์ชันนี้ **ไม่ได้มีไว้ใช้สร้าง Event/Callback** (หากต้องการให้เซิร์ฟเวอร์ตอบกลับเมื่อเกิดเหตุการณ์ ต้องใช้ `add_handler!` แทน)
pub fn create_native(input: TokenStream) -> TokenStream {
    let native = parse_macro_input!(input as CreateNative);
    let generated = generate_native_wrapper(&native);
    generated.into()
}

/// ฟังก์ชันบริหารจัดการการสร้าง Rust Wrapper โค้ด
/// เป็นแกนหลักที่ทำหน้าที่เทียบชนิดข้อมูล (Type mapping) จาก Rust ให้รองรับกับ C
/// รวมทั้งเตรียมตัวแปรสำหรับการเปลี่ยนแปลงข้อมูลใน String/StringView
pub(crate) fn generate_native_wrapper(native: &CreateNative) -> proc_macro2::TokenStream {
    let name = &native.name;
    let orig_name = Ident::new(&format!("OMPRS_{name}"), name.span());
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

/// ฟังก์ชันตัวช่วยสำหรับสร้างตัวแปร static `AtomicUsize` ที่เก็บ function pointer
/// ของ C-FFI เป็น raw address — ปลอดภัยจาก data race เพราะใช้ atomic store/load
/// แทน `static mut` ที่เป็น UB หาก read ข้าม thread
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

/// ฟังก์ชันตัวช่วยสำหรับสร้างตัวบอดี้โค้ดในฟังก์ชันที่ถูกครอบ (User-Facing)
/// จะจัดการระบบป้องกันความปลอดภัยก่อนการใช้งาน Pointer ทุกรูปแบบ (Safety Checks),
/// การส่งคืนค่าเมื่อ Pointer เกิดข้อผิดพลาด (Fallback return), และการแปลงชนิดข้อมูลผลรับ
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
    fn generate_native_wrapper_emits_atomic_and_buffer_guard() {
        let parsed: CreateNative = syn::parse_str(
            "Config_GetAsString, cvar: str, output: mut str, output_len: usize, -> i32",
        )
        .expect("should parse Config_GetAsString");
        let output = generate_native_wrapper(&parsed).to_string();
        assert!(output.contains("OMPRS_Config_GetAsString"));
        assert!(output.contains("pub fn Config_GetAsString"));
        assert!(output.contains("checked_add"));
        assert!(output.contains("try_from"));
    }
}
