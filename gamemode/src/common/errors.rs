#[derive(Debug)]
pub(crate) enum GamemodeError {
    ConfigError(String),
}

impl std::fmt::Display for GamemodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConfigError(e) => write!(f, "Config Error: {}", e),
        }
    }
}
