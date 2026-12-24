use crate::{
    error,
    models::user::{self, User},
    state::State,
    validated,
};
use axum::{
    extract,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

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
    validated::Json(req): validated::Json<RegisterReq>,
) -> Response {
    match try_register(state, req).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_register(state: State, req: RegisterReq) -> Result<Response, error::Code> {
    let user = User::find_in_db(&state.db, req.username.clone()).await;
    if user.is_ok() {
        return Err(error::Code::UsernameAlreadyExists);
    }

    let user = User::new(req.username, req.email, req.password)?;
    let user = user.register_in_db(&state.db).await?;

    let token = user::issue_token(&state.db, user.id).await?;

    Ok(RegisterResp { user, token }.into())
}

// /api/login
#[derive(Deserialize)]
pub struct LoginReq {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResp {
    user: User,
}

impl Into<Response> for LoginResp {
    fn into(self) -> Response {
        (axum::http::StatusCode::OK, axum::Json(self)).into_response()
    }
}

pub async fn login(
    extract::State(state): extract::State<State>,
    validated::Json(req): validated::Json<LoginReq>,
) -> Response {
    match try_login(state, req).await {
        Ok(resp) => resp,
        Err(e) => e.into(),
    }
}

async fn try_login(state: State, req: LoginReq) -> Result<Response, error::Code> {
    let user = User::find_in_db(&state.db, req.username).await?;
    let valid = user.verify_password(&state.db, req.password).await?;
    if !valid {
        return Err(error::Code::PasswordIncorrect);
    }

    Ok(LoginResp { user }.into())
}
