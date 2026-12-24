use serde::{Deserialize, Serialize};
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
    let data = jsonwebtoken::decode::<Claims>(
        token.as_str(),
        &jsonwebtoken::DecodingKey::from_secret(secret.as_bytes())?,
        &jsonwebtoken::Validation::default(),
    )?;

    Ok(data.claims.sub == user_id.to_string()
        && data.claims.exp < chrono::Utc::now().timestamp() as usize)
}
