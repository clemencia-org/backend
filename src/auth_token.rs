use serde::{Deserialize, Serialize};
use tracing::debug;
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
struct Claims {
    pub sub: String,
    pub jti: Uuid,
    pub exp: usize,
}

pub fn new(secret: String, user_id: i64) -> anyhow::Result<String> {
    let jti = Uuid::new_v4();
    let expires = chrono::Utc::now() + chrono::TimeDelta::minutes(120);

    let claims = Claims {
        sub: user_id.to_string(),
        jti,
        exp: expires.timestamp() as usize,
    };

    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(secret.as_bytes())?,
    )?;

    Ok(token)
}

pub fn verify(secret: String, token: String, user_id: i64) -> anyhow::Result<bool> {
    debug!("verifying token: {token}");

    let data = jsonwebtoken::decode::<Claims>(
        token.as_str(),
        &jsonwebtoken::DecodingKey::from_secret(secret.as_bytes())?,
        &jsonwebtoken::Validation::default(),
    )
    .inspect_err(|e| debug!("Failed to decode token: {e}"))?;

    debug!("token user id: {}, actual id: {user_id}", data.claims.sub);

    debug!(
        "token expiration time: {}, current time: {}",
        data.claims.exp,
        chrono::Utc::now().timestamp()
    );

    let result = data.claims.sub == user_id.to_string()
        && data.claims.exp > chrono::Utc::now().timestamp() as usize;

    debug!(?result);

    Ok(result)
}

pub fn get_user_id(secret: String, token: &str) -> anyhow::Result<i64> {
    debug!("Getting user of: {token}");

    let data = jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(secret.as_bytes())?,
        &jsonwebtoken::Validation::default(),
    )?;

    debug!("Got id {}", data.claims.sub);

    Ok(data.claims.sub.parse()?)
}
