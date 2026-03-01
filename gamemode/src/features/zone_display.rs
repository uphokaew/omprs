use crate::features::map_zones;
use omprs::{
    players::Player,
    run_async,
    runtime::run_on_main_thread,
    textdraws::{PlayerTextDraw, TextDrawAlignmentTypes, TextDrawStyle},
    types::{colour::Colour, vector::Vector2},
};

use std::time::Duration;
use tokio::time;

/// ตัวเลขฟอนต์ที่ใช้ (Font 1 หรือ Font 2 มักจะอ่านง่ายกว่าบน TextDraw)
const FONT_STYLE: TextDrawStyle = TextDrawStyle::FontAharoniBold;

pub fn init() {
    log::info!("Player Map Zones system initialized.");
}

pub fn on_player_connect(player_id: i32) {
    if let Some(player) = Player::from_id(player_id) {
        // ตำแหน่งมุมขวาล่าง หรือใต้เวลาเซิร์ฟเวอร์
        // ตัวอย่าง: x: 611.0, y: 35.0 (ใต้เวลาบนขวานิดนึง)
        let pos = Vector2::new(611.0, 35.0);

        // สร้าง Player TextDraw สำหรับแสดงชื่อเมือง
        if let Some(td) = player.create_player_text_draw(pos, "San Andreas") {
            // ตั้งค่ารูปแบบของ TextDraw ให้คล้ายกันตัวเวลา
            let _ = td.alignment(TextDrawAlignmentTypes::Right);
            let _ = td.set_letter_size(Vector2::new(0.35, 1.1));
            let _ = td.color(Colour::from_rgba(0xFFFFFFFF));
            let _ = td.set_outline(1);
            let _ = td.set_proportional(true);
            let _ = td.set_style(FONT_STYLE);
            let _ = td.show();

            let td_id = td.get_id();

            // สร้าง Task ผูกติดกับผู้เล่น
            run_async!(async move {
                let mut interval = time::interval(Duration::from_secs(1));
                // ใช้ Arc Mutex เพื่อเก็บสถานะข้าม Thread ได้อย่างสมบูรณ์แบบโดยไม่รอ Block การทำงานของ Main Thread
                let last_zone_state = std::sync::Arc::new(tokio::sync::Mutex::new("Unknown"));

                loop {
                    interval.tick().await;
                    let last_zone_clone = last_zone_state.clone();

                    run_on_main_thread(move || {
                        if let Some(p) = Player::from_id(player_id) {
                            let pos = p.get_pos();
                            let current_zone = map_zones::get_zone_name(pos.x, pos.y, pos.z);

                            // เราใช้ try_lock ใน Main Thread เพื่อหลีกเลี่ยงการกระตุก (Deadlock) ถอดออกไม่ได้
                            if let Ok(mut last_zone) = last_zone_clone.try_lock() {
                                if current_zone != *last_zone {
                                    *last_zone = current_zone;

                                    if let Some(textdraw) = PlayerTextDraw::from_id(td_id, &p) {
                                        let _ = textdraw.set_string(current_zone);
                                        let _ = textdraw.show();
                                    }
                                }
                            }
                        }
                    });
                }
            });
        }
    }
}
