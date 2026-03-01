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
    pub(crate) return_type: Option<(Type, bool)>, // (Type, is_struct)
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

        // [กรณี 1] ถ้าชื่อพารามิเตอร์ลงท้ายด้วย "_len" (ความยาวของ String Buffer)
        // ข้ามข้อจำกัดการใส่ pointer เพราะเป็นแค่ตัวเลข i32/usize ธรรมดา
        if p_name.to_string().ends_with("_len") {
            param_list.push(quote!(#p_name: #p_type,));
            continue;
        }

        if param.is_mut {

            // [กรณี 2] ถ้าเป็น String แบบ Mmutable (ต้องการเขียนทับ/รับค่ากลับมาจาก C)
            if p_type == "str" {
				
                // เปลี่ยน Type ของพารามิเตอร์ในฝั่ง Rust ให้รับเป็น &mut String แทน
                param_list.push(quote!(#p_name: &mut String,));

                let addr_var_name = Ident::new(&format!("addr_{p_name}"), p_name.span());
                let addr_len = Ident::new(&format!("{p_name}_len"), p_name.span());
                let addr_buf = Ident::new(&format!("{p_name}_buf"), p_name.span());

                // สร้างชุดคำสั่งเตรียม Buffer (SmallVec) และจองพื้นที่หน่วยความจำล่วงหน้า
                // เพื่อให้ C++ ฝั่ง open.mp สามารถเขียน String กลับมาได้อย่างปลอดภัย
                address_decl_stmts.push(quote!(
                    let mut #addr_buf: crate::smallvec::SmallVec<[std::ffi::c_char; 1024]> = crate::smallvec::smallvec![0 as std::ffi::c_char; #addr_len + 1];
                    let mut #addr_var_name = crate::types::stringview::StringView::new(#addr_buf.as_mut_ptr(), #addr_len + 1);
                ));

                // ส่ง Pointer เข้าไปตอนเรียกใช้ฟังก์ชัน C
                orig_arg_list.push(quote!(&mut #addr_var_name,));

                // ดึงข้อมูล String ที่ถูกแก้กลับมาอัปเดตใส่ &mut String ตัวต้นทางของ Rust
                mutate_stmts.push(quote!(
                    *#p_name = #addr_var_name.get_data();
                ));

                // ประกาศ Type ของฟังก์ชัน C ต้นทางให้ตรงกัน (รับ StringView Pointer)
                orig_param_list.push(quote!(#p_name: *mut crate::types::stringview::StringView,));
            } else {
			
                // [กรณี 3] ถ้าเป็น Primitive Type แบบ Mutable (เช่น &mut i32, &mut f32)
                param_list.push(quote!(#p_name: &mut #p_type,));
                orig_arg_list.push(quote!(#p_name,));
                orig_param_list.push(quote!(#p_name: *mut #p_type,));
            }
        } else if param.is_struct {
		
            // [กรณี 4] ถ้ารับค่าเป็น Struct ของ SA-MP (เช่น Player, Vehicle)
            // ให้รับมารูปแบบ Reference (&Player) แล้วดึง Raw Handle (*const c_void) โยนเข้า C
            param_list.push(quote!(#p_name: &#p_type,));
            orig_arg_list.push(quote!(#p_name.get_handle(),));
            orig_param_list.push(quote!(#p_name: *const std::ffi::c_void,));
        } else if p_type == "str" {

            // [กรณี 5] ถ้ารับข้อความ String ธรรมดา (อ่านอย่างเดียว Read-only)
            let string_ident = Ident::new(&format!("{p_name}_cstring"), p_name.span());

            // สั่งแปลง &str ของ Rust เป็น CString ที่ลงท้ายด้วยอักขระ Null (\0)
            string_conversion_stmts.push(quote!(
                let #string_ident = crate::types::stringview::encode_to_cstring(#p_name);
            ));

            // โยน Pointer ของ CString ไปให้ฝั่ง C
            orig_arg_list.push(quote!(#string_ident.as_ptr(),));
            param_list.push(quote!(#p_name: &#p_type,));
            orig_param_list.push(quote!(#p_name: *const std::ffi::c_char,));
        } else {

            // [กรณี 6] ชนิดข้อมูลพื้นฐานอื่นๆ (i32, f32, bool แบบ Pass-by-value)
            param_list.push(quote!(#p_name: #p_type,));
            orig_arg_list.push(quote!(#p_name,));
            orig_param_list.push(quote!(#p_name: #p_type,));
        }
    }

    let decl_address_var = build_address_variable(&orig_name, &orig_param_list, return_type);

    let user_func = build_user_function(
        name,
        &orig_name,
        &param_list,
        &orig_arg_list,
        return_type,
        &address_decl_stmts,
        &string_conversion_stmts,
        &mutate_stmts,
    );

    quote!(
        #decl_address_var
        #user_func
    )
}

/// ฟังก์ชันตัวช่วยสำหรับสร้างตัวแปร Pointer แบบ Static Mutable (`unsafe extern "C"`)
/// ที่จะใช้ถือสิทธิและการเข้าถึงจุดเชื่อมต่อของฟังก์ชัน C-FFI ไว้
fn build_address_variable(
    orig_name: &Ident,
    orig_param_list: &[proc_macro2::TokenStream],
    return_type: &Option<(Type, bool)>,
) -> proc_macro2::TokenStream {
    let ret_type_tokens = if let Some((r_type, is_struct)) = return_type {
        if *is_struct {
            quote!(-> *const std::ffi::c_void)
        } else {
            quote!(-> #r_type)
        }
    } else {
        quote!()
    };

    quote!(
        #[doc(hidden)]
        pub static mut #orig_name: Option<unsafe extern "C" fn(#(#orig_param_list)*) #ret_type_tokens> = None;
    )
}

/// ฟังก์ชันตัวช่วยสำหรับสร้างตัวบอดี้โค้ดในฟังก์ชันที่ถูกครอบ (User-Facing)
/// จะจัดการระบบป้องกันความปลอดภัยก่อนการใช้งาน Pointer ทุกรูปแบบ (Safety Checks),
/// การส่งคืนค่าเมื่อ Pointer เกิดข้อผิดพลาด (Fallback return), และการแปลงชนิดข้อมูลผลรับ
fn build_user_function(
    name: &Ident,
    orig_name: &Ident,
    param_list: &[proc_macro2::TokenStream],
    orig_arg_list: &[proc_macro2::TokenStream],
    return_type: &Option<(Type, bool)>,
    address_decl_stmts: &[proc_macro2::TokenStream],
    string_conversion_stmts: &[proc_macro2::TokenStream],
    mutate_stmts: &[proc_macro2::TokenStream],
) -> proc_macro2::TokenStream {

    // 1. สร้างก้อนคำสั่งสำหรับเรียก "ยิงฟังก์ชันเชื่อมต่อ" (Calling Statement)
    // ตรงจุดนี้จะดึง Pointer `unsafe extern "C"` ถ้าฟังก์ชัน SA-MP โหลดไม่สำเร็จจะติด Option::None ไป
    let call_stmt = match return_type {
        Some((_, is_struct)) if *is_struct => quote!(

            // [Safety Check สำหรับการคืนค่าเป็นแฮนเดิลอ็อบเจ็กต์ Struct]
            // ทำการ `?` คืนค่า Option::None หาก Pointer โหลด C Plugin ไม่ขึ้น
            let func_opt = unsafe { #orig_name };
          

            let func = func_opt?;
            let ret_val = unsafe { func(#(#orig_arg_list)*) };
        ),
        Some(_) => quote!(

            // [Safety Check สำหรับการคืนค่าเบสิก พื้นฐาน (i32, bool, f32)]
            // คืนค่า Default (เช่น 0 หรือ false) หากฟังก์ชันหาย ไม่ให้ทำเกิดการ Panic
            let func_opt = unsafe { #orig_name };

            let Some(func) = func_opt else {
                return Default::default();
            };
            let ret_val = unsafe { func(#(#orig_arg_list)*) };
        ),
        None => quote!(

            // [Safety Check สำหรับที่ไม่ได้คืนอะไร (void)]
            // Return หนีหน้าง่ายๆ หากเรียก C Pointer ไม่ขึ้น
            let func_opt = unsafe { #orig_name };
            let Some(func) = func_opt else {
                return;
            };
            let ret_val = unsafe { func(#(#orig_arg_list)*) };
        ),
    };

    // 2. จัดเรียงเนื้อหาโค้ดด้านในฟังก์ชัน (Body) เป็นชั้น ๆ จากบนลงล่าง
    let mut body = Vec::new();

    // [ขั้นที่ 1] สร้างตัวแปรจองพื้นที่หน่วยความจำ Buffer (จากกรณีที่ 2 ในฟังก์ชันก่อนหน้า)
    body.extend(address_decl_stmts.iter().cloned());

    // [ขั้นที่ 2] เตรียมเข้ารหัสสตริง Rust ของตัวแปรอ่านเล่นให้เป็น CString (จากกรณีที่ 5)
    body.extend(string_conversion_stmts.iter().cloned());

    // [ขั้นที่ 3] ยิงฟังก์ชันของ C-FFI ที่เตรียมไว้ด้านบน (+ ยำ Pointer เข้าไป)
    body.push(call_stmt);

    // [ขั้นที่ 4] ดึงค่า StringView กลับมาอัปเดตใส่ &mut String ตัวต้นทางของ Rust (จากกรณีที่ 2)
    body.extend(mutate_stmts.iter().cloned());

    // 3. กำหนดรูปแบบผลลัพธ์ (Return Format) หุ้มเข้ากับตัวฟังก์ชัน User Facing จริงๆ
    if let Some((r_type, is_struct)) = return_type {
        if *is_struct {
	
            // [รูปแบบ A] คืนค่าเป็น C Pointer สำหรับแฮนเดิล
            let r_str = r_type.to_token_stream().to_string();

            // เช็กชื่อ Class ของอ็อบเจ็กต์ ถ้ามันเกี่ยวข้องกับ Player เจาะจง
            // ต้องเตรียมบริบท `*player` แทรกเข้าไปตอนครอบเป็น Object ให้ Rust
            let return_expr = if r_str == "PlayerObject"
                || r_str == "PlayerTextDraw"
                || r_str == "PlayerTextLabel"
            {
                quote!(Some(#r_type::new(ret_val, *player)))
            } else {
                quote!(Some(#r_type::new(ret_val)))
            };

            // อัดตัวเช็ก ถ้าผลลัพธ์ C คืน Pointer เน่า (is_null) มาให้ตีกลับเป็น None
            body.push(quote!(
                if ret_val.is_null() {
                    None
                } else {
                    #return_expr
                }
            ));

            quote!(
                pub fn #name(#(#param_list)*) -> Option<#r_type> {
                    #(#body)*
                }
            )
        } else {

            // [รูปแบบ B] คืนค่าชนิดเบสิคทั่วไป
            body.push(quote!(ret_val));
            quote!(
                pub fn #name(#(#param_list)*) -> #r_type {
                    #(#body)*
                }
            )
        }
    } else {

        // [รูปแบบ C] คืนค่าว่าง (void) แบบไม่มีออปชัน
        quote!(
            pub fn #name(#(#param_list)*) {
                #(#body)*
            }
        )
    }
}
