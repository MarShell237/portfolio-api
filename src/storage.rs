use std::sync::Arc;

use actix_multipart::form::tempfile::TempFile;
use object_store::{
    Attribute, Attributes, ObjectStore, ObjectStoreExt, aws::AmazonS3Builder, buffered::BufWriter,
    path::Path as StorePath,
};
use tokio::io::AsyncWriteExt;

use crate::config::{
    S3_ACCESS_KEY_ID, S3_BUCKET, S3_DEFAULT_REGION, S3_ENDPOINT, S3_SECRET_ACCESS_KEY, S3_URL,
};
use crate::errors::AppError; // adapte le chemin

// Taille du morceau gardé en RAM pendant l'envoi.
// S3 exige au moins 5 Mo par morceau pour un envoi en plusieurs parties.
const CHUNK_SIZE: usize = 5 * 1024 * 1024;

#[derive(Clone)]
pub struct Storage {
    store: Arc<dyn ObjectStore>,
}

impl Storage {
    /// Initialisation : appelée une seule fois dans main().
    /// Pour ajouter un autre driver plus tard, c'est ici (et seulement ici) qu'on change.
    pub fn new() -> Self {
        let s3 = AmazonS3Builder::new()
            .with_endpoint(S3_ENDPOINT.as_str())
            .with_region(S3_DEFAULT_REGION.as_str())
            .with_bucket_name(S3_BUCKET.as_str())
            .with_access_key_id(S3_ACCESS_KEY_ID.as_str())
            .with_secret_access_key(S3_SECRET_ACCESS_KEY.as_str())
            .with_allow_http(S3_ENDPOINT.starts_with("http://"))
            .build()
            .expect("Configuration S3 invalide");

        Self {
            store: Arc::new(s3),
        }
    }

    /// Envoie le fichier reçu dans S3, par morceaux (sans le charger en entier en RAM).
    /// Renvoie le chemin RELATIF à stocker en base (ex: "comments/abc.png").
    pub async fn upload(&self, folder: &str, file: TempFile) -> Result<String, AppError> {
        // 1. nom généré par nous, on garde seulement l'extension d'origine
        let ext = file
            .file_name
            .as_deref()
            .and_then(|name| name.rsplit_once('.'))
            .map(|(_, ext)| ext.to_lowercase())
            .unwrap_or_else(|| "bin".to_string());
        let path = format!("{folder}/{}.{ext}", uuid::Uuid::new_v4());

        // 2. le Content-Type permet au navigateur d'afficher l'image au lieu de la télécharger
        let mut attributes = Attributes::new();
        if let Some(mime) = &file.content_type {
            attributes.insert(
                Attribute::ContentType,
                mime.essence_str().to_string().into(),
            );
        }

        // 3. ouvrir le fichier temporaire (déjà sur le disque, actix l'y a écrit)
        let mut source = tokio::fs::File::open(file.file.path())
            .await
            .map_err(|e| AppError::internal(format!("Lecture du fichier: {e}")))?;

        // 4. préparer l'envoi vers S3
        let mut writer = BufWriter::with_capacity(
            self.store.clone(),
            StorePath::from(path.as_str()),
            CHUNK_SIZE,
        )
        .with_attributes(attributes);

        // 5. copier du disque vers S3, par petits blocs
        tokio::io::copy(&mut source, &mut writer)
            .await
            .map_err(|e| AppError::internal(format!("Échec de l'upload: {e}")))?;

        // 6. terminer l'envoi : sans cet appel, le fichier n'est pas finalisé
        writer
            .shutdown()
            .await
            .map_err(|e| AppError::internal(format!("Échec de l'upload: {e}")))?;

        Ok(path)
    }

    /// Supprime un fichier à partir de son chemin relatif stocké en base.
    pub async fn delete(&self, path: &str) -> Result<(), AppError> {
        self.store
            .delete(&StorePath::from(path))
            .await
            .map_err(|e| AppError::internal(format!("Échec de la suppression: {e}")))
    }

    /// Chemin relatif -> URL complète à renvoyer au front.
    pub fn url(path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            return path.to_string();
        }
        format!("{}/{}", S3_URL.trim_end_matches('/'), path)
    }

    pub async fn check_connection(&self) -> Result<(), AppError> {
        let path = StorePath::from("test/hello.txt");

        self.store
            .put(&path, "bonjour".into())
            .await
            .map_err(|e| AppError::internal(format!("Test S3 (envoi): {e}")))?;

        self.store
            .delete(&path)
            .await
            .map_err(|e| AppError::internal(format!("Test S3 (suppression): {e}")))?;

        Ok(())
    }

    pub fn url_opt(path: Option<String>) -> Option<String> {
        match path {
            Some(p) => Some(Self::url(p.as_str())),
            None => None,
        }
    }
}
