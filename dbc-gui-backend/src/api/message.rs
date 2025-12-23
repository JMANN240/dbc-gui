use std::str::FromStr;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use axum_extra::{TypedHeader, headers::{Authorization, authorization::Bearer}};
use dbc_gui_lib::{PostMessageRequest, ReadMessage, ReadUser, TokenClaims};
use jwt::VerifyWithKey;
use uuid::{Uuid, fmt::Hyphenated};

use crate::{AppState, db::{message::DbMessage, user::DbUser}, util::internal_server_error};

pub async fn get_message(
    State(state): State<AppState>,
    Path(uuid): Path<Uuid>,
) -> Result<Json<ReadMessage>, (StatusCode, String)> {
    let maybe_db_message = DbMessage::get_by_uuid(&state.pool, uuid)
        .await
        .map_err(internal_server_error)?;

    let db_message = maybe_db_message.ok_or((StatusCode::NOT_FOUND, String::from("message not found")))?;

    let read_message = ReadMessage::try_from(db_message).map_err(internal_server_error)?;

    Ok(Json(read_message))
}

pub async fn post_message(
    State(state): State<AppState>,
    TypedHeader(authorization): TypedHeader<Authorization<Bearer>>,
    Json(post_message_request): Json<PostMessageRequest>,
) -> Result<(StatusCode, String), (StatusCode, String)> {
     let token_claims: TokenClaims = authorization
        .token()
        .verify_with_key(&state.key)
        .map_err(internal_server_error)?;

    let uuid = Uuid::new_v4();

    let db_message = DbMessage::insert(
        &state.pool,
        uuid,
        token_claims.sub,
        post_message_request.name,
        post_message_request.can_id,
        post_message_request.size,
    )
    .await
    .map_err(internal_server_error)?;

    Ok((
        StatusCode::CREATED,
        db_message.uuid,
    ))
}
