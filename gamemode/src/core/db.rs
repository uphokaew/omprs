// ระบบจัดการฐานข้อมูลของ Gamemode
// (ที่นี่จะใช้จัดการ Entity / ORM หรือ SQLx Connection Pool)

pub struct Database {
    // pool: sqlx::MySqlPool,
}

impl Database {
    pub async fn connect(_dsn: &str) -> Self {
        log::info!("Connecting to the database...");
        Self {}
    }
}
