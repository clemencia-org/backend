use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use std::fmt::{self, Display};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Code {
    Unknown,
    FailedToHashPassword,
    FailedToGetRandomNumber,
    UserNotFound,
    DB,
    InvalidPayload,
    InvalidEndpoint,
    UsernameAlreadyExists,
    PasswordIncorrect,
    NoRefreshCookieProvided,
    InvalidRefreshToken,
    CouldNotDecodeHex,
    InvalidAccessToken,
    CourseNotFound,
    InvalidRole,
    InvalidLanguage,
    IO,
    InvalidCourseItemKind,
    UserAlreadyEnrolledInCourse,
    AnswerPoolTooLarge,
}

#[derive(Serialize)]
pub struct Error {
    message: String,
    pub code: u8,
}

impl From<std::io::Error> for Code {
    fn from(_: std::io::Error) -> Self {
        Self::IO
    }
}

impl From<hex::FromHexError> for Code {
    fn from(_: hex::FromHexError) -> Self {
        Self::CouldNotDecodeHex
    }
}

impl From<getrandom::Error> for Code {
    fn from(_: getrandom::Error) -> Self {
        Self::FailedToGetRandomNumber
    }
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

impl From<sea_orm::DbErr> for Code {
    fn from(_: sea_orm::DbErr) -> Self {
        Self::DB
    }
}

impl From<anyhow::Error> for Code {
    fn from(_: anyhow::Error) -> Self {
        Self::Unknown
    }
}

impl Into<Response> for Code {
    fn into(self) -> Response {
        match self {
            Self::Unknown
            | Self::FailedToHashPassword
            | Self::FailedToGetRandomNumber
            | Self::DB
            | Self::UserNotFound
            | Self::CouldNotDecodeHex
            | Self::CourseNotFound
            | Self::IO => Error::to_response(StatusCode::INTERNAL_SERVER_ERROR, self),
            Self::UsernameAlreadyExists | Self::UserAlreadyEnrolledInCourse => {
                Error::to_response(StatusCode::CONFLICT, self)
            }
            Self::PasswordIncorrect
            | Self::NoRefreshCookieProvided
            | Self::InvalidRefreshToken
            | Self::InvalidAccessToken => Error::to_response(StatusCode::UNAUTHORIZED, self),
            Self::InvalidPayload
            | Self::InvalidEndpoint
            | Self::InvalidRole
            | Self::InvalidLanguage
            | Self::InvalidCourseItemKind
            | Self::AnswerPoolTooLarge => Error::to_response(StatusCode::BAD_REQUEST, self),
        }
    }
}

impl IntoResponse for Code {
    fn into_response(self) -> Response {
        self.into()
    }
}

impl Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::FailedToHashPassword => "Failed to hash password",
                Self::FailedToGetRandomNumber => "Failed to get random number",
                Self::UserNotFound => "User not found",
                Self::DB => "Database error",
                Self::InvalidPayload => "Invalid payload",
                Self::InvalidEndpoint => "Invalid endpoint",
                Self::UsernameAlreadyExists => "Username already exists",
                Self::PasswordIncorrect => "Password incorrect",
                Self::NoRefreshCookieProvided => "No refresh cookie provided",
                Self::InvalidRefreshToken => "Invalid refresh token",
                Self::CouldNotDecodeHex => "Could not decode hex",
                Self::InvalidAccessToken => "Invalid access token",
                Self::CourseNotFound => "Course not found",
                Self::InvalidRole => "Invalid role",
                Self::InvalidLanguage => "Invalid language",
                Self::IO => "I/O error",
                Self::InvalidCourseItemKind => "Invalid course item kind",
                Self::UserAlreadyEnrolledInCourse => "User already enrolled in course",
                Self::AnswerPoolTooLarge => "Answer pool too large",
                _ => "Unknown",
            }
        )
    }
}

impl Error {
    pub fn to_response(status: axum::http::StatusCode, code: Code) -> Response {
        (
            status,
            axum::Json(Error {
                message: format!("{status}: {code}"),
                code: code as u8,
            }),
        )
            .into_response()
    }
}
