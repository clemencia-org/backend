use crate::{auth_token, error, models::user::User, state::State};
use axum::{extract, response::Response};
use axum_extra::headers;
use tracing::debug;

// /api/user/{id}
pub async fn user(
    extract::State(state): extract::State<State>,
    extract::Path(id): extract::Path<i64>,
    axum_extra::TypedHeader(auth): axum_extra::TypedHeader<
        headers::Authorization<headers::authorization::Bearer>,
    >,
) -> Response {
    match try_user(state, id, auth).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_user(
    state: State,
    id: i64,
    auth: headers::Authorization<headers::authorization::Bearer>,
) -> Result<Response, error::Code> {
    let token = auth.token();
    if !auth_token::verify(state.secret, token.to_string(), id)? {
        return Err(error::Code::InvalidAccessToken);
    }

    debug!("Calling find_by_id with id: {id}");

    Ok(User::find_by_id(&state.db, id).await?.into())
}

// /api/me
pub async fn me(
    extract::State(state): extract::State<State>,
    axum_extra::TypedHeader(auth): axum_extra::TypedHeader<
        headers::Authorization<headers::authorization::Bearer>,
    >,
) -> Response {
    match try_me(state, auth).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_me(
    state: State,
    auth: headers::Authorization<headers::authorization::Bearer>,
) -> Result<Response, error::Code> {
    let token = auth.token();
    Ok(
        User::find_by_id(&state.db, auth_token::get_user_id(state.secret, token)?)
            .await?
            .into(),
    )
}
