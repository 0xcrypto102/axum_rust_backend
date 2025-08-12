use diesel::r2d2::{ConnectionManager, Pool};
use diesel::PgConnection;

#[derive(Clone)]
pub struct AppState {
    pub db: Pool<ConnectionManager<PgConnection>>,
}

impl AppState {
    pub fn new(db: Pool<ConnectionManager<PgConnection>>) -> Self {
        Self { db }
    }
}
