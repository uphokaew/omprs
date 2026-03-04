pub mod config;
pub mod db;

pub fn init() {
    // โหลด Config และเริ่มเชื่อมต่อ Database ในชั้นนี้
    log::info!("Gamemode core systems initialized.");
}
