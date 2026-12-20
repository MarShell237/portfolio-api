use actix_identity::Identity;
use actix_multipart::form::MultipartForm;
use actix_web::{
    Responder,
    web::{Data, Path, ReqData},
};
use entities::users;
use sea_orm::{ActiveModelTrait, ActiveValue::Set};

use crate::{
    dtos::{forms::update_user_form::UpdateUserForm, responses::user_response::UserResponse}, errors::AppError, folder::Folder, helpers::{api_response::ApiResponse, app_state::AppState}, repositories::user_repositories,
};

pub async fn show(
    app_state: Data<AppState>,
    user_id: Path<i64>,
) -> Result<impl Responder, AppError> {
    let user = user_repositories::find_user_by_id(user_id.into_inner(), &app_state.db_pool).await?;

    if user.deleted_at.is_some() {
        let deleted_user = UserResponse {
            id: -user.id,
            picture: None,
            name: "Utilisateur supprimé".to_string(),
            email: "utilisateur@supprimer.com".to_string(),
            phone: user.phone,
            email_verified_at: None,
            deleted_at: user.deleted_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
            role: "VISITOR".to_string(),
        };
        return Ok(ApiResponse::ok(
            "Cet utilisateur n'existe plus.",
            Some(deleted_user),
        ));
    }

    let user_response = UserResponse::from(user);
    Ok(ApiResponse::ok(
        "Utilisateur récupéré avec succès.",
        Some(user_response),
    ))
}

pub async fn update(
    user_id: ReqData<i64>,
    request: MultipartForm<UpdateUserForm>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let (update_user_request_validated, picture) = request.into_inner().validate_and_split()?;
    let picture = match picture {
        Some(file) => {
            app_state.storage.delete(Folder::Users(*user_id).to_string().as_str()).await?;
            Some(app_state.storage.upload(Folder::Users(*user_id).to_string().as_str(), file).await?)
        }
        None => None
    };
    let new_user = user_repositories::update(&app_state.db_pool, *user_id, update_user_request_validated.name, picture).await?;
    let user_response = UserResponse::from(new_user);
    Ok(ApiResponse::ok(
        "Compte mis à jour avec succès.",
        Some(user_response),
    ))
}

pub async fn destroy(
    user_id: ReqData<i64>,
    user_session: Option<Identity>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let user = user_repositories::find_user_by_id(*user_id, &app_state.db_pool).await?;
    let session =
        user_session.ok_or_else(|| AppError::unauthorized("Authentification requise."))?;
    session.logout();
    let mut user_active_model: users::ActiveModel = user.into();
    user_active_model.deleted_at = Set(Some(chrono::Utc::now().naive_utc()));
    let _new_user = user_active_model
        .update(&app_state.db_pool)
        .await
        .map_err(AppError::from)?;
    Ok(ApiResponse::ok("Compte supprimé avec succès.", None::<()>))
}
