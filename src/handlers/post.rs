use sqlx::postgres;
use tokio::io::AsyncWrite;

use crate::{handlers::check_payload_fields, response::Response};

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

    Response::new_user(pool, username, email, password)
        .await
        .write(stream)
        .await
        .unwrap();
}
