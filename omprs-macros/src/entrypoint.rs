use proc_macro::{Span, TokenStream};
use quote::quote;
use syn::{
    ExprTuple, Ident, ItemFn, Lit, LitStr, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

/// โครงสร้างสำหรับจัดเก็บอาร์กิวเมนต์ที่ส่งเข้ามาในแอตทริบิวต์มาโคร `#[create_main]`
/// ฝั่งมาโครจะมองเห็นข้อมูลคู่ขนาน เช่น `name = "OMPRS Gamemode", version = (1, 0, 0, 0)`
struct EntryArgs {
    name: Option<Lit>,
    version: Option<ExprTuple>,
}

/// ติดตั้งระเบียบวิธี `Parse` ให้กับ `EntryArgs`
/// ทำหน้าที่แตก (Parse) กระแส Token (`TokenStream`) โค้ดดิบๆ ให้อยู่ในรูปตัวแปรโครงสร้างที่จัดการง่าย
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

/// ฟังก์ชันตัวประมวลผลหลักของมาโคร `create_main`
/// หน้าที่หลักคือการสร้าง Entry Point (จุดเริ่มต้นรัน) ให้กับ open.mp Component
/// ฟังก์ชันนี้จะเตรียมและสร้าง Callback ที่ C++ เรียกกลับมา (onReadyCB, onResetCB, onFreeCB)
/// รวมถึงตรวจสอบความปลอดภัยของ Pointer ต่างๆ ก่อนเชื่อมต่อระบบ
pub fn create_main(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as EntryArgs);

    // เลี่ยงการใช้ unwrap สุ่มสี่สุ่มห้า โดยกำหนดค่าเริ่มต้นให้กับชื่อ Component หากผู้ใช้ไม่ได้ระบุมา
    let component_name = args
        .name
        .unwrap_or_else(|| Lit::from(LitStr::new("OMPRS Gamemode", Span::call_site().into())));

    // กำหนดค่าเริ่มต้นให้กับเวอร์ชัน Component เป็น (0,0,0,1) ในกรณีที่ไม่ได้ระบุเวอร์ชันมา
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
            if let Err(e) = omprs::init_functions() {
                // ไม่สามารถหา C-API ได้ — log error และคืน null เพื่อบอก server ว่า component โหลดไม่ได้
                eprintln!("[omprs] Fatal: {e}");
                return std::ptr::null();
            }
            let Some(&create_fn) = omprs::Component_Create.get() else {
                return std::ptr::null();
            };

            let component_name_cstr = std::ffi::CString::new(#component_name)
                .unwrap_or_default();

            let component = create_fn(
                omprs::gen_uid(),
                // as_ptr() keeps ownership in `component_name_cstr`; the C-API
                // only needs the pointer during this call and does not retain it.
                // into_raw() would transfer ownership to C with no way to reclaim it,
                // causing a memory leak on every component load.
                component_name_cstr.as_ptr(),
                omprs::ComponentVersion {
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
