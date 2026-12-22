use std::collections::HashMap;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};
use tracing::debug;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

// TODO: Add more methods
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Method {
    Get,
    Post,
}

impl TryFrom<&str> for Method {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "GET" => Ok(Method::Get),
            "POST" => Ok(Method::Post),
            m => Err(anyhow::anyhow!("unsupported method: {m}")),
        }
    }
}

static MAX_BODY_LEN: usize = 1024 * 1024; // 1MiB

pub async fn parse(mut stream: impl AsyncBufRead + Unpin) -> anyhow::Result<Request> {
    let mut buf = String::new();
    stream.read_line(&mut buf).await?;

    let mut parts = buf.split_whitespace();

    let method: Method = parts
        .next()
        .ok_or(anyhow::anyhow!("missing method"))
        .and_then(TryInto::try_into)?;
    let path: String = parts
        .next()
        .ok_or(anyhow::anyhow!("missing path"))
        .map(Into::into)?;

    let mut headers = HashMap::new();

    loop {
        buf.clear();
        stream.read_line(&mut buf).await?;

        if buf.is_empty() || buf == "\n" || buf == "\r\n" {
            break;
        }

        let mut comps = buf.split(":");
        let key = comps
            .next()
            .ok_or(anyhow::anyhow!("missing header name"))?
            .to_lowercase();
        let value = comps
            .next()
            .ok_or(anyhow::anyhow!("missing header value"))?
            .trim();

        headers.insert(key.to_string(), value.to_string());
    }

    let mut len = match headers.get("content-length") {
        Some(l) => l.parse::<usize>().unwrap(),
        None => 0,
    };

    if len > MAX_BODY_LEN {
        len = MAX_BODY_LEN;
    }

    let mut buf = vec![0; len];
    stream.read_exact(&mut buf).await?;

    debug!(
        "Read HTTP request's body: {}",
        String::from_utf8(buf.clone())?
    );

    Ok(Request {
        method,
        path,
        headers,
        body: Vec::from(buf),
    })
}
