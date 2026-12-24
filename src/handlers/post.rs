use std::fmt;

use crate::{
    auth_token, error,
    models::{refresh_token::RefreshToken, user::User},
    state::State,
    validated,
};
use axum::{
    extract,
    response::{IntoResponse, Response},
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use serde::{Deserialize, Serialize};
use tracing::debug;

const REFRESH_COOKIE: &str = "refresh_token";

// /api/register
#[derive(Deserialize)]
pub struct RegisterReq {
    username: String,
    email: String,
    password: String,
}

#[derive(Serialize)]
struct RegisterResp {
    user: User,
    token: String,
}

impl Into<Response> for RegisterResp {
    fn into(self) -> Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

pub async fn register(
    extract::State(state): extract::State<State>,
    jar: CookieJar,
    validated::Json(req): validated::Json<RegisterReq>,
) -> Response {
    match try_register(state, jar, req).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_register(
    state: State,
    jar: CookieJar,
    req: RegisterReq,
) -> Result<Response, error::Code> {
    let user = User::find_in_db(&state.db, req.username.clone()).await;
    if user.is_ok() {
        return Err(error::Code::UsernameAlreadyExists);
    }

    let user = User::new(req.username, req.email, req.password)?;

    debug!("About to insert user in DB");
    let user = user.register_in_db(&state.db).await?;
    debug!("Successfully inserted user into DB");

    let token = auth_token::new(state.secret, user.id)?;

    let refresh_token = RefreshToken::new(&state.db, user.id, chrono::TimeDelta::hours(24)).await?;

    let cookie = Cookie::build((REFRESH_COOKIE, hex::encode(refresh_token)))
        .http_only(true)
        .same_site(SameSite::Strict)
        .path("/api/refresh")
        .max_age(time::Duration::hours(24))
        .build();

    let jar = jar.add(cookie);
    let resp: Response = RegisterResp { user, token }.into();

    Ok((jar, resp).into_response())
}

// /api/login
#[derive(Deserialize, Serialize)]
pub struct LoginReq {
    username: String,
    password: String,
    stay_signed_in: bool,
}

#[derive(Serialize)]
struct LoginResp {
    user: User,
    token: String,
}

impl Into<Response> for LoginResp {
    fn into(self) -> Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

pub async fn login(
    extract::State(state): extract::State<State>,
    jar: CookieJar,
    validated::Json(req): validated::Json<LoginReq>,
) -> Response {
    debug!(
        "got login request: {}",
        serde_json::to_string(&req).unwrap()
    );
    match try_login(state, jar, req).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_login(state: State, jar: CookieJar, req: LoginReq) -> Result<Response, error::Code> {
    let user = User::find_in_db(&state.db, req.username).await?;
    let valid = user.verify_password(&state.db, req.password).await?;
    if !valid {
        return Err(error::Code::PasswordIncorrect);
    }

    let token = auth_token::new(state.secret, user.id)?;

    let expiry = if req.stay_signed_in {
        chrono::TimeDelta::days(30)
    } else {
        chrono::TimeDelta::hours(24)
    };
    let refresh_token = RefreshToken::new(&state.db, user.id, expiry).await?;

    let cookie = Cookie::build((REFRESH_COOKIE, hex::encode(refresh_token)))
        .http_only(true)
        .same_site(SameSite::Strict)
        .path("/api/refresh")
        .max_age(if req.stay_signed_in {
            time::Duration::days(30)
        } else {
            time::Duration::hours(24)
        })
        .build();

    let jar = jar.add(cookie);
    let resp: Response = LoginResp { user, token }.into();

    Ok((jar, resp).into_response())
}

// /api/refresh
#[derive(Deserialize)]
pub struct RefreshReq {
    user_id: i64,
}

#[derive(Serialize)]
struct RefreshResp {
    token: String,
}

impl Into<Response> for RefreshResp {
    fn into(self) -> Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

pub async fn refresh(
    extract::State(state): extract::State<State>,
    jar: CookieJar,
    validated::Json(req): validated::Json<RefreshReq>,
) -> Response {
    match try_refresh(state, jar, req).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_refresh(
    state: State,
    jar: CookieJar,
    req: RefreshReq,
) -> Result<Response, error::Code> {
    let Some(cookie) = jar.get(REFRESH_COOKIE) else {
        return Err(error::Code::NoRefreshCookieProvided);
    };

    let Ok(old_raw): Result<[u8; 32], _> = hex::decode(cookie.value())?.as_slice().try_into()
    else {
        return Err(error::Code::CouldNotDecodeHex);
    };

    let refresh_token = RefreshToken::rotate(
        &state.db,
        req.user_id,
        chrono::TimeDelta::hours(24),
        old_raw,
    )
    .await?;

    let cookie = Cookie::build((REFRESH_COOKIE, hex::encode(refresh_token)))
        .http_only(true)
        .same_site(SameSite::Strict)
        .path("/api/refresh")
        .max_age(time::Duration::hours(24))
        .build();

    let jar = jar.add(cookie);
    let resp: Response = RefreshResp {
        token: auth_token::new(state.secret, req.user_id)?,
    }
    .into();

    Ok((jar, resp).into_response())
}
