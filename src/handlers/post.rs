use std::io::Cursor;

use crate::{
    error,
    handlers::check_payload,
    response::{self, Response},
    user::User,
};
use serde::Deserialize;
use sqlx::postgres;
use tokio::io::AsyncWrite;

#[derive(Deserialize)]
struct RegisterReq {
    username: String,
    email: String,
    password: String,
}
pub async fn register<O: AsyncWrite + Unpin>(
    body: serde_json::Value,
    pool: &postgres::PgPool,
    stream: &mut O,
) {
    let req: Option<RegisterReq> = check_payload(body, stream).await;
    if req.is_none() {
        return;
    }

    let req = req.unwrap();

    let user = User::find_in_db(pool, req.username.clone()).await;
    if user.is_ok() {
        Response::from_error(
            response::HttpStatus::Conflict,
            error::Code::UsernameAlreadyExists,
        )
        .write(stream)
        .await
        .unwrap();
    } else {
        Response::new_user(pool, req.username, req.email, req.password)
            .await
            .write(stream)
            .await
            .unwrap();
    }
}

#[derive(Deserialize)]
struct LoginReq {
    username: String,
    password: String,
}
pub async fn login<O: AsyncWrite + Unpin>(
    body: serde_json::Value,
    pool: &postgres::PgPool,
    stream: &mut O,
) {
    let req: Option<LoginReq> = check_payload(body, stream).await;
    if req.is_none() {
        return;
    }

    let resp = match authenticate(req.unwrap(), pool).await {
        Ok(resp) => resp,
        Err(resp) => resp,
    };

    resp.write(stream).await.unwrap();
}

async fn authenticate(
    req: LoginReq,
    pool: &postgres::PgPool,
) -> Result<Response<Cursor<Vec<u8>>>, Response<Cursor<Vec<u8>>>> {
    let user = User::find_in_db(pool, req.username)
        .await
        .map_err(|e| Response::from_error(response::HttpStatus::InternalServerError, e))?;

    let valid = user
        .verify_password(pool, req.password)
        .await
        .map_err(|e| Response::from_error(response::HttpStatus::InternalServerError, e))?;

    if !valid {
        return Err(Response::from_error(
            response::HttpStatus::Conflict,
            error::Code::PasswordIncorrect,
        ));
    }

    Ok(Response::from_user(user))
}
