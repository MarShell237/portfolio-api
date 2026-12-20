mod api;
mod config;
mod dtos;
mod enums;
mod errors;
mod handlers;
mod helpers;
mod middlewares;
mod repositories;

use actix_cors::Cors;
use actix_identity::IdentityMiddleware;
use actix_session::{
    SessionMiddleware,
    config::{CookieContentSecurity, PersistentSession, TtlExtensionPolicy},
    storage::RedisSessionStore,
};
use actix_web::{
    App, HttpServer, ResponseError,
    cookie::{Key, SameSite, time::Duration},
    middleware::{Compress, Logger},
    web,
};
use actix_web_validator::JsonConfig;
use config::{
    ALLOWED_ORIGIN, APP_PORT, APP_URL, COOKIE_DOMAIN, COOKIE_NAME, COOKIE_SECURE, DATABASE_URL,
    REDIS_URL, S3_ACCESS_KEY_ID, S3_BUCKET, S3_DEFAULT_REGION, S3_ENDPOINT, S3_SECRET_ACCESS_KEY,
    S3_URL,
};
use helpers::app_state::AppState;
use migrations::{Migrator, MigratorTrait};
use object_store::{ObjectStoreExt, aws::AmazonS3Builder};
use sea_orm::{Database, DatabaseConnection};

use crate::errors::AppError;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    let db_pool: DatabaseConnection = Database::connect(&*DATABASE_URL).await.unwrap();

    let key = Key::generate();
    let redis = RedisSessionStore::new(&*REDIS_URL).await.unwrap();
    Migrator::up(&db_pool, None).await.unwrap();

    let s3 = AmazonS3Builder::new()
        .with_endpoint(S3_ENDPOINT.as_str())
        .with_region(S3_DEFAULT_REGION.as_str())
        .with_bucket_name(S3_BUCKET.as_str())
        .with_access_key_id(S3_ACCESS_KEY_ID.as_str())
        .with_secret_access_key(S3_SECRET_ACCESS_KEY.as_str())
        .with_allow_http(S3_ENDPOINT.starts_with("http://"))
        .build()
        .unwrap();

    s3.put(&object_store::path::Path::from("test/hello.txt"), "bonjour".into())
        .await
        .unwrap();
    println!("Fichier envoyé : {}/test/hello.txt", S3_URL.as_str());
    // s3.delete(&object_store::path::Path::from("test/hello.txt")).await.unwrap();
    // println!("Fichier supprimé");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(&ALLOWED_ORIGIN)
            .supports_credentials()
            .max_age(3600);

        let json_config = JsonConfig::default().error_handler(|err, _| {
            let app_err = AppError::from(err);
            actix_web::error::InternalError::from_response("", app_err.error_response()).into()
        });

        App::new()
            .app_data(web::Data::new(AppState {
                db_pool: db_pool.clone(),
                s3: s3.clone(),
            }))
            .app_data(json_config)
            .configure(api::config)
            .wrap(IdentityMiddleware::default())
            .wrap(
                SessionMiddleware::builder(redis.clone(), key.clone())
                    .cookie_name(COOKIE_NAME.clone())
                    .cookie_domain(COOKIE_DOMAIN.clone())
                    .cookie_secure(*COOKIE_SECURE)
                    .cookie_same_site(SameSite::Lax)
                    .cookie_http_only(true)
                    .cookie_content_security(CookieContentSecurity::Signed)
                    .session_lifecycle(
                        PersistentSession::default()
                            .session_ttl_extension_policy(TtlExtensionPolicy::OnEveryRequest)
                            .session_ttl(Duration::days(7)),
                    )
                    .build(),
            )
            .wrap(Compress::default())
            .wrap(Logger::default())
            .wrap(cors)
    })
    .bind((APP_URL.as_str(), *APP_PORT))
    .unwrap()
    .run()
    .await
}
