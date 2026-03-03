// Custom Error ของระบบ เพื่อใช้จัดการพฤติกรรมเวลาเกิดปัญหาแทนการ Panic
#[derive(Debug)]
pub enum GamemodeError {
    DatabaseError(String),
    PlayerNotLogged(String),
    SystemError(String),
}

impl std::fmt::Display for GamemodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DatabaseError(e) => write!(f, "Database Error: {}", e),
            Self::PlayerNotLogged(e) => write!(f, "Access Denied: {}", e),
            Self::SystemError(e) => write!(f, "Internal System Error: {}", e),
        }
    }
}
