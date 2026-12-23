use std::io::Cursor;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::response;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Code {
    Unknown,
    FailedToHashPassword,
    UserNotFound,
    SQL,
    InvalidPayload,
    InvalidEndpoint,
    IncorrectContentType,
    UsernameAlreadyExists,
    PasswordIncorrect,
}

#[derive(Serialize, Deserialize)]
pub struct Error {
    message: String,
    pub code: u8,
}

impl From<argon2::password_hash::Error> for Code {
    fn from(_: argon2::password_hash::Error) -> Self {
        Self::FailedToHashPassword
    }
}

impl From<argon2::password_hash::phc::Error> for Code {
    fn from(_: argon2::password_hash::phc::Error) -> Self {
        Self::FailedToHashPassword
    }
}

impl From<sqlx::Error> for Code {
    fn from(_: sqlx::Error) -> Self {
        Self::SQL
    }
}

impl From<anyhow::Error> for Code {
    fn from(_: anyhow::Error) -> Self {
        Self::Unknown
    }
}

impl response::Response<Cursor<Vec<u8>>> {
    pub fn from_error(status: response::HttpStatus, code: Code) -> Self {
        response::Response::from_json(
            status,
            json!(Error {
                message: status.to_string(),
                code: code as u8
            }),
        )
    }
}
