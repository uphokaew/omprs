#![allow(clippy::too_many_arguments)]
use proc_macro::TokenStream;
mod entrypoint;
mod natives;

/// สร้างฟังก์ชัน Entry Point สำหรับคอมโพเนนต์เมื่อถูกโหลด
/// ซึ่งจำเป็นสำหรับการคำนวณและเตรียมพร้อมที่อยู่ของฟังก์ชัน (Function Address) ทั้งหมดในระบบ
#[proc_macro_attribute]
pub fn main(args: TokenStream, input: TokenStream) -> TokenStream {
    entrypoint::create_main(args, input)
}

/// สร้างฟังก์ชันสำหรับการเรียกใช้งาน Native ฟังก์ชันในคอมโพเนนต์
/// str - สำหรับข้อมูลประเภทข้อความ (String)
/// struct - สำหรับจัดการพอยน์เตอร์ของออบเจกต์ใน open.mp
#[proc_macro]
pub fn native(args: TokenStream) -> TokenStream {
    natives::create_native(args)
}
