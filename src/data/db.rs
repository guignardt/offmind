use std::ops::Deref;

use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppDb(SqlitePool);

impl Deref for AppDb {
    type Target = SqlitePool;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AppDb {
    pub fn new(inner: SqlitePool) -> Self {
        Self(inner)
    }
}
