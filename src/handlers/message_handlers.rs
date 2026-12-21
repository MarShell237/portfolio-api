use actix_multipart::form::MultipartForm;
use actix_web::{Responder, web::Data};

use crate::{
    dtos::{forms::message_form::MessageForm, responses::message_response::MessageResponse},
    errors::AppError,
    folder::Folder,
    helpers::{api_response::ApiResponse, app_state::AppState},
    repositories::message_repositories,
};

pub async fn store(
    request: MultipartForm<MessageForm>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let (message_request, attachment) = request.into_inner().validate_and_split()?;
    let message = message_repositories::create(message_request, &app_state.db_pool).await?;
    let attachment = match attachment {
        Some(file) => Some(
            app_state
                .storage
                .upload(Folder::Messages(message.id).to_string().as_str(), file)
                .await?,
        ),
        None => None,
    };
    let message_with_attachment =
        message_repositories::add_attachment(&app_state.db_pool, message.id, attachment).await?;
    let message_response = MessageResponse::from(message_with_attachment);
    Ok(ApiResponse::created(
        "Le message a été envoyé aux administrateurs avec succès",
        Some(message_response),
    ))
}
