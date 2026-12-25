use crate::{
    auth_token, error,
    models::{course::Course, enrollment},
    state::State,
};
use axum::{
    extract,
    response::{IntoResponse, Response},
};
use axum_extra::headers;

pub mod auth;

pub async fn enroll(
    extract::State(state): extract::State<State>,
    extract::Path(slug): extract::Path<String>,
    axum_extra::TypedHeader(auth): axum_extra::TypedHeader<
        headers::Authorization<headers::authorization::Bearer>,
    >,
) -> Response {
    match try_enroll(state, slug, auth).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_enroll(
    state: State,
    slug: String,
    auth: headers::Authorization<headers::authorization::Bearer>,
) -> Result<Response, error::Code> {
    let token = auth.token();
    let id = auth_token::get_user_id(state.secret, token)?;

    let course = Course::find_in_db(&state.db, slug).await?;

    enrollment::enroll(&state.db, id, course.id).await?;

    Ok(axum::http::StatusCode::OK.into_response())
}
