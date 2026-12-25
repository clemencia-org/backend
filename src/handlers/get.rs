use crate::{
    auth_token, error,
    models::{self, course::Course, course_item::CourseItemResp, user::User},
    state::State,
    storage,
};
use axum::{
    extract,
    response::{IntoResponse, Response},
};
use axum_extra::headers;
use serde::{Deserialize, Serialize};
use tracing::debug;
use uuid::Uuid;

// /api/user/{id}
#[derive(Serialize)]
struct UserResp {
    user: User,
    courses: Vec<Course>,
}

impl Into<Response> for UserResp {
    fn into(self) -> Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}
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

    let user = User::find_by_id(&state.db, id).await?;
    let course_ids = models::enrollment::courses(&state.db, id).await?;

    let mut courses = Vec::new();
    for id in course_ids {
        courses.push(Course::find_by_id(&state.db, id).await?);
    }

    Ok(UserResp { user, courses }.into())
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

    let user = User::find_by_id(&state.db, auth_token::get_user_id(state.secret, token)?).await?;
    let course_ids = models::enrollment::courses(&state.db, user.id).await?;

    let mut courses = Vec::new();
    for id in course_ids {
        courses.push(Course::find_by_id(&state.db, id).await?);
    }

    Ok(UserResp { user, courses }.into())
}

// /api/course/{slug}
#[derive(Serialize)]
struct CourseResp {
    pub course: Course,
    pub items: Vec<CourseItemResp>,
}

impl Into<Response> for CourseResp {
    fn into(self) -> Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

pub async fn course(
    extract::State(state): extract::State<State>,
    extract::Path(slug): extract::Path<String>,
) -> Response {
    match try_course(state, slug).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_course(state: State, slug: String) -> Result<Response, error::Code> {
    let course = Course::find_in_db(&state.db, slug).await?;
    let course_items = course.get_items(&state.db).await?;

    let mut items = Vec::with_capacity(course_items.len());
    for item in course_items {
        items.push(item.into_response())
    }

    Ok(CourseResp { course, items }.into())
}

#[derive(Deserialize)]
pub struct MediaPath {
    course: i64,
    item: i64,
    id: Uuid,
}

// /api/image/{course}/{item}/{id}
pub async fn image(
    extract::State(state): extract::State<State>,
    extract::Path(path): extract::Path<MediaPath>,
    axum_extra::TypedHeader(auth): axum_extra::TypedHeader<
        headers::Authorization<headers::authorization::Bearer>,
    >,
) -> Response {
    match try_image(state, path, auth).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_image(
    state: State,
    path: MediaPath,
    _auth: headers::Authorization<headers::authorization::Bearer>,
) -> Result<Response, error::Code> {
    // TODO: Check user role.

    let content = storage::read(
        &state.storage,
        format!("image/{}/{}/{}.png", path.course, path.item, path.id),
    )?;

    Ok((
        axum::http::StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "image/png")],
        axum::body::Body::from(content),
    )
        .into_response())
}

// /api/audio/{course}/{item}/{id}
pub async fn audio(
    extract::State(state): extract::State<State>,
    extract::Path(path): extract::Path<MediaPath>,
    axum_extra::TypedHeader(auth): axum_extra::TypedHeader<
        headers::Authorization<headers::authorization::Bearer>,
    >,
) -> Response {
    match try_audio(state, path, auth).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_audio(
    state: State,
    path: MediaPath,
    _auth: headers::Authorization<headers::authorization::Bearer>,
) -> Result<Response, error::Code> {
    // TODO: Check user role.

    let content = storage::read(
        &state.storage,
        format!("audio/{}/{}/{}.mp3", path.course, path.item, path.id),
    )?;

    Ok((
        axum::http::StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "audio/mp3")],
        axum::body::Body::from(content),
    )
        .into_response())
}
