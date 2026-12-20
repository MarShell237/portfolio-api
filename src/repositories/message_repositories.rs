use entities::messages;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, DatabaseConnection, EntityTrait};

use crate::{dtos::requests::message_request::MessageRequestValidated, errors::AppError};

pub async fn create(
    message_request_validated: MessageRequestValidated,
    db_pool: &DatabaseConnection,
) -> Result<messages::Model, AppError> {
    Ok(messages::ActiveModel {
        name: Set(message_request_validated.name),
        email: Set(message_request_validated.email),
        phone: Set(Some(message_request_validated.phone)),
        subject: Set(message_request_validated.subject),
        message: Set(message_request_validated.message),
        ..Default::default()
    }
    .insert(db_pool)
    .await?)
}

pub async fn find_or_fail(
    db_pool: &DatabaseConnection,
    message_id: i64,
) -> Result<messages::Model, AppError> {
    messages::Entity::find_by_id(message_id)
        .one(db_pool)
        .await?
        .ok_or_else(|| AppError::not_found("message not found"))
}

pub async fn add_attachment(
    db_pool: &DatabaseConnection,
    message_id: i64,
    attachment: Option<String>,
) -> Result<messages::Model, AppError> {
    let message = find_or_fail(db_pool, message_id).await?;
    let mut message_active_model: messages::ActiveModel = message.into();
    message_active_model.attachment = Set(attachment);
    let new_message = message_active_model.update(db_pool).await.map_err(AppError::from)?;
    Ok(new_message)
}
