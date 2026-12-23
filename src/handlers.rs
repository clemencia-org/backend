use crate::{
    error,
    request::Request,
    response::{self, Response},
};
use sqlx::postgres;
use tokio::io::AsyncWrite;
use tracing::debug;

mod post;

async fn check_payload<O: AsyncWrite + Unpin, T: serde::de::DeserializeOwned>(
    payload: serde_json::Value,
    stream: &mut O,
) -> Option<T> {
    match serde_json::from_value::<T>(payload) {
        Ok(payload) => Some(payload),
        Err(_) => {
            Response::from_error(
                response::HttpStatus::BadRequest,
                error::Code::InvalidPayload,
            )
            .write(stream)
            .await
            .unwrap();
            None
        }
    }
}

fn get_json_body(req: Request) -> serde_json::Value {
    serde_json::from_str(String::from_utf8(req.body).unwrap().as_str()).unwrap()
}

async fn handler_pre<O: AsyncWrite + Unpin>(req: Request, stream: &mut O) -> Option<String> {
    let endpoint = req.path.strip_prefix("/api/").unwrap().to_string();
    let endpoint = endpoint
        .strip_prefix('/')
        .unwrap_or(endpoint.as_str())
        .to_string();

    let ct = req.headers.get("content-type");
    if ct.is_none() || ct.unwrap() != "application/json" {
        Response::from_error(
            response::HttpStatus::BadRequest,
            error::Code::IncorrectContentType,
        )
        .write(stream)
        .await
        .unwrap();
        return None;
    }

    Some(endpoint)
}

pub async fn get<O: AsyncWrite + Unpin>(req: Request, pool: &postgres::PgPool, stream: &mut O) {
    let endpoint = handler_pre(req.clone(), stream).await;
    if endpoint.is_none() {
        return;
    }

    let endpoint = endpoint.unwrap();

    debug!("endpoint: {endpoint}");

    match endpoint.as_str() {
        _ => {
            Response::from_error(
                response::HttpStatus::BadRequest,
                error::Code::InvalidEndpoint,
            )
            .write(stream)
            .await
            .unwrap();
        }
    }
}

pub async fn post<O: AsyncWrite + Unpin>(req: Request, pool: &postgres::PgPool, stream: &mut O) {
    let endpoint = handler_pre(req.clone(), stream).await;
    if endpoint.is_none() {
        return;
    }

    let endpoint = endpoint.unwrap();

    debug!("endpoint: {endpoint}");

    match endpoint.as_str() {
        "register" => post::register(get_json_body(req), pool, stream).await,
        "login" => post::login(get_json_body(req), pool, stream).await,
        _ => {
            Response::from_error(
                response::HttpStatus::BadRequest,
                error::Code::InvalidEndpoint,
            )
            .write(stream)
            .await
            .unwrap();
        }
    }
}
