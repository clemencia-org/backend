use sqlx::postgres;
use tokio::io::AsyncWrite;

use crate::{
    error,
    handlers::check_payload_fields,
    response::{self, Response},
    user::User,
};

pub async fn register<O: AsyncWrite + Unpin>(
    body: serde_json::Value,
    pool: &postgres::PgPool,
    stream: &mut O,
) {
    if !check_payload_fields(
        vec![
            "username".to_string(),
            "email".to_string(),
            "password".to_string(),
        ],
        body.clone(),
        stream,
    )
    .await
    {
        return;
    }

    let username = body.get("username").unwrap().to_string();
    let email = body.get("email").unwrap().to_string();
    let password = body.get("password").unwrap().to_string();

    let user = User::find_in_db(pool, username.clone()).await;
    if user.is_ok() {
        Response::from_error(
            response::HttpStatus::Conflict,
            error::Code::UsernameAlreadyExists,
        )
        .write(stream)
        .await
        .unwrap();
    } else {
        Response::new_user(pool, username, email, password)
            .await
            .write(stream)
            .await
            .unwrap();
    }
}
