//! โครงสร้างจำเพาะสำหรับท่าทางภาพเคลื่อนไหว (Animation Data)
//!
//! โมดูลนี้กำหนดรูปแบบและค่าสัมประสิทธิ์สำหรับเก็บรายละเอียดการแสดง
//! แอนิเมชันของตัวละครผู้เล่น (ลูป, ล็อกตำแหน่ง, ระยะเวลา ฯลฯ)
/// ข้อมูลของท่าทางแอนิเมชันและพฤติกรรมการเล่น
#[derive(Clone, Debug, Default)]
pub struct AnimationData {
    /// ความรวดเร็วหรือสปีดในการแสดงท่าทาง (ตามปกติมักจะอยู่ที่ 4.0 หรือ 4.1)
    pub delta: f32,
    /// ระบุว่าแอนิเมชันจะเล่นซ้ำแบบลูปหรือไม่ (true = วนลูป, false = เล่นรอบเดียวจบ)
    pub looping: bool,
    /// แช่แข็งพิกัดแนวนอน X ในขณะที่ระบบแอนิเมชันทำงาน (ห้ามขยับตัวตามท่าท่าง)
    pub lock_x: bool,
    /// แช่แข็งพิกัดแนวตั้ง Y ในขณะที่ระบบแอนิเมชันทำงาน (ห้ามขยับตัวตามท่าท่าง)
    pub lock_y: bool,
    /// ค้างท่าทางนั้นไว้หลังจากแอนิเมชันเล่นจบลงแล้ว (หากเป็น false จะเด้งกลับท่ายืนปกติ)
    pub freeze: bool,
    /// เวลาที่ใช้ในการเล่นแอนิเมชันหน่วยเป็นมิลลิวินาที (ถ้าเป็น 0 หมายถึงปล่อยให้เล่นจนจบเองหรือจบตามลูป)
    pub time: i32,
    /// ชุดไลบรารีแอนิเมชันของ San Andreas (เช่น "PED", "`ON_LOOKERS`")
    lib: String,
    /// รหัสชื่อของท่าทาง (เช่น "`WALK_drunk`", "`wave_loop`")
    name: String,
}

impl AnimationData {
    #[must_use]
    pub fn new(
        delta: f32,
        looping: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
        lib: &str,
        name: &str,
    ) -> Self {
        AnimationData {
            delta,
            looping,
            lock_x,
            lock_y,
            freeze,
            time,
            lib: lib.into(),
            name: name.into(),
        }
    }

    #[must_use]
    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    #[must_use]
    pub fn get_animation_library(&self) -> String {
        self.lib.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::AnimationData;

    #[test]
    fn animation_data_getters_and_default() {
        let anim = AnimationData::new(4.1, true, false, false, true, 500, "PED", "WALK_drunk");
        assert_eq!(anim.get_animation_library(), "PED");
        assert_eq!(anim.get_name(), "WALK_drunk");
        assert!(anim.looping);
        assert!(anim.freeze);
        assert_eq!(anim.time, 500);

        let def = AnimationData::default();
        assert_eq!(def.get_animation_library(), "");
        assert_eq!(def.get_name(), "");
    }
}
