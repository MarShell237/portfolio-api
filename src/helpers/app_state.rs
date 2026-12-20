use crate::storage::Storage;
use sea_orm::DatabaseConnection;

pub struct AppState {
    pub db_pool: DatabaseConnection,
    pub storage: Storage,
}
