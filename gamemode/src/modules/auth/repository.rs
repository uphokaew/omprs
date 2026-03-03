pub struct AuthRepository {
    // โครงสร้าง Connection Database หรือ Cache
}

impl Default for AuthRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthRepository {
    pub fn new() -> Self {
        Self {}
    }

    // pub fn is_registered(&self, username: &str) -> bool {
    //     // SQL: SELECT id FROM accounts WHERE username = ?
    //     false
    // }
}
