use crate::common::errors::GamemodeError;
use serde::Deserialize;
use std::fmt;
use std::sync::OnceLock;

#[derive(Deserialize, Debug, Default)]
pub(crate) struct ServerConfig {
    pub redis_url: String,
    pub database_url: String,
}

static INSTANCE: OnceLock<ServerConfig> = OnceLock::new();

impl ServerConfig {
    pub(crate) fn init() -> Result<&'static Self, GamemodeError> {
        if INSTANCE.get().is_none() {
            dotenvy::dotenv().ok();

            let config = envy::from_env().map_err(|e| GamemodeError::ConfigError(e.to_string()))?;
            let _ = INSTANCE.set(config);
        }

        Ok(Self::get())
    }

    #[inline(always)]
    pub(crate) fn get() -> &'static Self {
        INSTANCE
            .get()
            .expect("[System] Error: Tried to use Config before init!")
    }
}

impl fmt::Display for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hide = |s: &String| if s.is_empty() { "[EMPTY]" } else { "[HIDDEN]" };
        write!(
            f,
            "ServerConfig {{ url_db: {}, redis: {} }}",
            hide(&self.database_url),
            hide(&self.redis_url)
        )
    }
}
