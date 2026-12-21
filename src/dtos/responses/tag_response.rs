use entities::tags;
use sea_orm::entity::prelude::DateTime;
use serde::Serialize;

use crate::storage::Storage;

#[derive(Serialize)]
pub struct TagResponse {
    pub id: i64,
    pub icon: Option<String>,
    pub name: String,
    pub slug: String,
    pub color: String,
    pub description: String,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

impl From<tags::Model> for TagResponse {
    fn from(tag: tags::Model) -> Self {
        Self {
            id: tag.id,
            icon: Storage::url_opt(tag.icon),
            name: tag.name,
            slug: tag.slug,
            color: tag.color,
            description: tag.description,
            created_at: tag.created_at,
            updated_at: tag.updated_at,
        }
    }
}
