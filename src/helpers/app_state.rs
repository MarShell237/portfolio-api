use object_store::aws::AmazonS3;
use sea_orm::DatabaseConnection;

pub struct AppState {
    pub db_pool: DatabaseConnection,
    pub s3: AmazonS3,
}
