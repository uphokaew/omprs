use serde::Deserialize;
use std::fmt;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Debug)]
pub struct ServerConfig {
    pub redis_url: String,
    pub database_url: String,
}

static INSTANCE: OnceLock<ServerConfig> = OnceLock::new();

impl ServerConfig {
    pub fn global() -> &'static Self {
        INSTANCE.get_or_init(|| {
            dotenvy::dotenv().ok();
            envy::from_env().expect("Failed to parse environment variables")
        })
    }
}

impl fmt::Display for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ServerConfig {{ url_db: {}, redis: {} }}",
            if self.database_url.is_empty() {
                "[EMPTY]"
            } else {
                "[HIDDEN]"
            },
            if self.redis_url.is_empty() {
                "[EMPTY]"
            } else {
                "[HIDDEN]"
            },
        )
    }
}
