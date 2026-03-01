use chrono::{FixedOffset, Timelike, Utc};
use omprs::{
    core::SetWorldTime,
    run_async,
    runtime::run_on_main_thread,
    textdraws::{TextDraw, TextDrawAlignmentTypes, TextDrawStyle},
    types::{colour::Colour, vector::Vector2},
};
use std::time::Duration;
use tokio::time;

/// โซนเวลาประเทศไทย (GMT+7)
const THAI_TIME_OFFSET: i32 = 7 * 3600;

/// ตัวเลขฟอนต์ที่ใช้ (Font 1 หรือ Font 2 มักจะอ่านง่ายกว่าบน TextDraw)
const FONT_STYLE: TextDrawStyle = TextDrawStyle::FontAharoniBold;

pub fn init() {
    // ตำแหน่งตามคำแนะนำ: x: 610.0, y: 20.0 (มุมขวาบน)
    let pos = Vector2::new(611.0, 20.0);

    // สร้าง TextDraw สำหรับแสดงเวลา
    if let Some(td) = TextDraw::create(pos, "00:00:00") {
        // ตั้งค่ารูปแบบของ TextDraw
        let _ = td.set_alignment(TextDrawAlignmentTypes::Right);
        let _ = td.set_letter_size(Vector2::new(0.40, 1.2)); // ให้ตัวอักษรไม่ใหญ่เกินไป
        let _ = td.set_color(Colour::from_rgba(0xFFFFFFFF)); // สีตัวอักษรเป็นสีขาว (RGBA)
        let _ = td.set_outline(1); // มีขอบสีดำ 1 pixel
        let _ = td.set_proportional(true); // ปรับระยะห่างตัวอักษรให้พอดี
        let _ = td.set_style(FONT_STYLE); // ฟอนต์

        let td_id = td.get_id();

        // ใช้งาน Coroutine/Async task เสมอเพื่อให้ไม่กระตุกเธรดหลักของ Server
        run_async!(async move {
            let mut interval = time::interval(Duration::from_secs(1));
            let tz_offset = FixedOffset::east_opt(THAI_TIME_OFFSET).unwrap();
            let mut last_hour = -1;

            // จอง Memory ไว้ล่วงหน้าสำหรับ String 8 ตัวอักษร ("00:00:00")
            // ช่วยลดการจอง Memory ย่อยๆ (Allocation) ใหม่ทุกครั้งที่ลูปทำงาน
            let mut time_buffer = String::with_capacity(8);

            loop {
                interval.tick().await;

                // ดึงเวลาปัจจุบันในโซนเวลาที่ตั้งไว้
                let now = Utc::now().with_timezone(&tz_offset);
                let current_hour = now.hour() as i32;

                // เคลียร์ค่าเดิมใน Buffer โดยไม่คืน Memory แล้วเขียนค่าใหม่ทับลงไป (Zero-Allocation Loop)
                use std::fmt::Write;
                time_buffer.clear();
                let _ = write!(
                    &mut time_buffer,
                    "{:02}:{:02}:{:02}",
                    current_hour,
                    now.minute(),
                    now.second()
                );

                let hour_changed = current_hour != last_hour;
                last_hour = current_hour;

                // Clone string เพื่อส่งข้าม thread
                // การ clone ตรงนี้เลี่ยงไม่ได้ใน safe Rust แต่ string ขนาดเล็ก 8 bytes กินโหลดจิ๊บจ๊อยมาก
                let time_str_to_send = time_buffer.clone();

                run_on_main_thread(move || {
                    // หากเซิร์ฟเวอร์ยังทำงานอยู่เราจึงจะใช้ออบเจกต์ TextDraw ได้
                    if let Some(textdraw) = TextDraw::from_id(td_id) {
                        // อัปเดตแพ็คเก็ตข้อความเวลาโลกเบาๆ แทนการโชว์ใหม่ทุกวิ
                        let _ = textdraw.set_string(&time_str_to_send);
                        let _ = textdraw.show_for_all();

                        // ปรับเวลาของแผนที่โลกในเกม ก็ต่อเมื่อเวลาผ่านไป 1 ชั่วโมงจริงๆ ไม่ใช่รันทุกวิ
                        if hour_changed {
                            SetWorldTime(current_hour);
                        }
                    }
                });
            }
        });

        log::info!("Server time system initialized.");
    } else {
        log::error!("Failed to create global server time textdraw.");
    }
}
