//! ระบบคำนวณคณิตศาสตร์สำหรับ Animation และการ Interpolation

/// ฟังก์ชันควบคุมค่า `t` ให้อยู่ในกรอบ 0.0 ถึง 1.0 เสมอ (ป้องกันอนิเมชันทะลุเป้าหมาย)
#[inline(always)]
pub fn clamp01(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}

/// ฟังก์ชันสมการ Lerp พื้นฐาน (ใช้หาจุดกึ่งกลางระหว่างค่า 2 ค่า)
#[inline(always)]
pub fn lerp(start: f32, end: f32, t: f32) -> f32 {
    start + (end - start) * t
}

// ==========================================
// Easing Functions
// ==========================================

/// ความเร็วคงที่ (ทื่อๆ แข็งๆ)
#[inline(always)]
pub fn linear(t: f32) -> f32 {
    t
}

/// เริ่มช้า -> ปลายเร็ว (เหมาะกับของตกจากฟ้า / เหยียบคันเร่ง)
#[inline(always)]
pub fn ease_in_quad(t: f32) -> f32 {
    t * t
}

/// เริ่มเร็ว -> ปลายช้า (เหมาะกับ UI เด้งขึ้นมา / รถเบรก)
#[inline(always)]
pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// เริ่มช้า -> กลางเร็ว -> ปลายช้า (ธรรมชาติที่สุด)
#[inline(always)]
pub fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// เอฟเฟกต์เด้งดึ๋งตอนจบ (เหมาะกับหน้าต่างแจ้งเตือน Error)
#[inline(always)]
pub fn ease_out_bounce(mut t: f32) -> f32 {
    let n1 = 7.5625;
    let d1 = 2.75;

    if t < 1.0 / d1 {
        n1 * t * t
    } else if t < 2.0 / d1 {
        t -= 1.5 / d1;
        n1 * t * t + 0.75
    } else if t < 2.5 / d1 {
        t -= 2.25 / d1;
        n1 * t * t + 0.9375
    } else {
        t -= 2.625 / d1;
        n1 * t * t + 0.984375
    }
}
