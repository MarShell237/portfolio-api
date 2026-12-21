use entities::projects;
use sea_orm::entity::prelude::DateTime;
use serde::Serialize;

use crate::storage::Storage;

#[derive(Serialize)]
pub struct ProjectCollection {
    pub id: i64,
    pub cover_image: Option<String>,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    // pub content: String,
    pub estimated_cost: i64,
    pub reading_time: i64,
    pub views_count: i64,
    pub is_pinned: bool,
    pub published_at: Option<DateTime>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

impl From<projects::Model> for ProjectCollection {
    fn from(project: projects::Model) -> Self {
        Self {
            id: project.id,
            cover_image: Storage::url_opt(project.cover_image),
            title: project.title,
            slug: project.slug,
            excerpt: project.excerpt,
            // content: project.content,
            estimated_cost: project.estimated_cost,
            reading_time: project.reading_time,
            views_count: project.views_count,
            is_pinned: project.is_pinned,
            published_at: project.published_at,
            created_at: project.created_at,
            updated_at: project.updated_at,
        }
    }
}
