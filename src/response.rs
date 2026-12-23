use maplit::hashmap;
use std::{
    collections::HashMap,
    fmt::{Display, Formatter},
    io::Cursor,
};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};

#[derive(Debug, Clone)]
pub struct Response<S: AsyncRead + Unpin> {
    pub status: HttpStatus,
    pub headers: HashMap<String, String>,
    pub data: S,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum HttpStatus {
    Unauthorized,
    InternalServerError,
    Ok,
    NotFound,
    BadRequest,
    Conflict,
}

impl<S: AsyncRead + Unpin> Response<S> {
    pub fn status_and_headers(&self) -> String {
        let headers = self
            .headers
            .iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .collect::<Vec<_>>()
            .join("\r\n");

        format!("HTTP/1.1 {}\r\n{headers}\r\n\r\n", self.status)
    }

    pub async fn write<O: AsyncWrite + Unpin>(mut self, stream: &mut O) -> anyhow::Result<()> {
        stream
            .write_all(self.status_and_headers().as_bytes())
            .await?;

        tokio::io::copy(&mut self.data, stream).await?;

        Ok(())
    }
}

impl Display for HttpStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpStatus::Ok => write!(f, "200 Ok"),
            HttpStatus::BadRequest => write!(f, "400 Bad Request"),
            HttpStatus::Unauthorized => write!(f, "401 Unauthorized"),
            HttpStatus::NotFound => write!(f, "404 Not Found"),
            HttpStatus::Conflict => write!(f, "409 Conflict"),
            HttpStatus::InternalServerError => write!(f, "500 Internal Server Error"),
        }
    }
}

impl Response<Cursor<Vec<u8>>> {
    pub fn from_json(status: HttpStatus, data: serde_json::Value) -> Self {
        let bytes = data.to_string().into_bytes();

        let headers = hashmap! {
                "Content-Type".to_string() => "application/json".to_string(),
                "Content-Length".to_string() => bytes.len().to_string()
        };

        Self {
            status,
            headers,
            data: Cursor::new(bytes),
        }
    }
}
