use crate::{auth_token, error, models::refresh_token::RefreshToken, state::State};
use axum::{
    extract,
    response::{IntoResponse, Response},
};
use axum_extra::{extract::CookieJar, headers};

pub mod auth;

// /api/logout
pub async fn logout(
    extract::State(state): extract::State<State>,
    axum_extra::TypedHeader(auth): axum_extra::TypedHeader<
        headers::Authorization<headers::authorization::Bearer>,
    >,
    jar: CookieJar,
) -> Response {
    match try_logout(state, auth, jar).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_logout(
    state: State,
    auth: headers::Authorization<headers::authorization::Bearer>,
    jar: CookieJar,
) -> Result<Response, error::Code> {
    let token = auth.token();
    let id = auth_token::get_user_id(state.secret, token)?;

    let Some(cookie) = jar.get(auth::REFRESH_COOKIE) else {
        return Err(error::Code::NoRefreshCookieProvided);
    };

    let Ok(raw): Result<[u8; 32], _> = hex::decode(cookie.value())?.as_slice().try_into() else {
        return Err(error::Code::CouldNotDecodeHex);
    };

    RefreshToken::delete(&state.db, raw, id, chrono::Utc::now().into()).await?;

    Ok(axum::http::StatusCode::OK.into_response())
}
