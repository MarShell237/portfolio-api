use actix_identity::Identity;
use actix_multipart::form::MultipartForm;
use actix_web::{
    Responder,
    web::{Data, Path, Query, ReqData},
};

use crate::{
    dtos::{forms::comment_form::CommentForm, responses::comment_response::CommentResponse},
    enums::user_role::UserRole,
    errors::AppError,
    folder::Folder,
    helpers::{api_response::ApiResponse, app_state::AppState, pagination_meta::PaginationParams},
    repositories::{comment_repositories, user_repositories},
};

pub async fn index(
    comment_id: Path<i64>,
    query: Query<PaginationParams>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let (comments, meta) = comment_repositories::get_children_of_comments(
        *comment_id,
        query.page.unwrap_or(1),
        &app_state.db_pool,
    )
    .await?;
    let comments_response: Vec<CommentResponse> =
        comments.into_iter().map(CommentResponse::from).collect();
    Ok(ApiResponse::ok_with_pagination(
        "Commentaires enfants récupérés avec succès.",
        Some(comments_response),
        meta,
    ))
}

pub async fn get_comment_meta(
    comment_id: Path<i64>,
    session: Option<Identity>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let user_id = session
        .and_then(|identity| identity.id().ok())
        .and_then(|id_str| id_str.parse::<i64>().ok())
        .unwrap_or(-1);
    let comment_meta = comment_repositories::get_comment_meta(
        comment_id.into_inner(),
        user_id,
        &app_state.db_pool,
    )
    .await?;
    Ok(ApiResponse::ok(
        "métadonnées du commentaire récupérées avec succès",
        Some(comment_meta),
    ))
}

pub async fn store(
    request: MultipartForm<CommentForm>,
    comment_id: Path<i64>,
    user_id: ReqData<i64>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let (comment_request, attachment) = request.into_inner().validate_and_split()?;
    let admin = user_repositories::get_first_admin(&app_state.db_pool).await?;
    let sub_comment = comment_repositories::create_sub_comment(
        *user_id,
        *comment_id,
        comment_request.content,
        &app_state.db_pool,
    )
    .await?;
    let attachment = match attachment {
        Some(file) => Some(
            app_state
                .storage
                .upload(Folder::Comments(sub_comment.id).to_string().as_str(), file)
                .await?,
        ),
        None => None,
    };
    let sub_comment_with_attachment = comment_repositories::add_attachment(&app_state.db_pool, sub_comment.id, attachment).await?;
    let comment_response = CommentResponse::from(sub_comment_with_attachment);
    Ok(ApiResponse::ok(
        "Votre commentaire a été ajouté avec succès !",
        Some(comment_response),
    ))
}

pub async fn destroy(
    comment_id: Path<i64>,
    user_id: ReqData<i64>,
    app_state: Data<AppState>,
) -> Result<impl Responder, AppError> {
    let comment = comment_repositories::find_or_fail(*comment_id, &app_state.db_pool).await?;
    if !comment.commenter_id != *user_id
        && !user_repositories::has_role(*user_id, UserRole::ADMIN, &app_state.db_pool).await?
    {
        return Err(AppError::forbidden(
            "Vous n'êtes pas le créateur de ce commentaire.",
        ));
    }
    comment_repositories::delete(comment, &app_state.db_pool).await?;
    Ok(ApiResponse::ok(
        "Le commentaire a été supprimé avec succès.",
        None::<()>,
    ))
}
