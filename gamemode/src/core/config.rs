// ระบบจัดการ Config (อ่านจาก .env, JSON, YAML)
pub struct Config {
    pub server_name: String,
    pub max_players: u32,
}

impl Config {
    pub fn load() -> Self {
        Self {
            server_name: "Roleplay Server".to_string(),
            max_players: 100,
        }
    }
}
