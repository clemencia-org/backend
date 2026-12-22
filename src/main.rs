use dotenv::dotenv;
use sqlx::postgres;
use tokio::{io::BufStream, net::TcpListener};
use tracing::info;

mod error;
mod languages;
mod request;
mod response;
mod user;

static DEFAULT_PORT: &str = "8080";
static DEFAULT_ADDR: &str = "0.0.0.0";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    dotenv().ok();

    // Connect to the DB
    let pool = postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("DATABASE_URL").expect("DATABASE_URL must be set"))
        .await
        .expect("Failed to create pool");

    info!("Successfully connected to the DataBase");

    // Get address from cmdline if provided
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_ADDR.to_string());

    // Get port from cmdline if provided
    let port: u16 = std::env::args()
        .nth(2)
        .unwrap_or_else(|| DEFAULT_PORT.to_string())
        .parse()?;

    // Listen on provided address
    let listener = TcpListener::bind(format!("{addr}:{port}")).await.unwrap();

    info!("listening on: {}", listener.local_addr()?);

    loop {
        let (stream, addr) = listener.accept().await?;
        let mut stream = BufStream::new(stream);
        let p = pool.clone();

        tokio::spawn(async move {
            info!(?addr, "new connection");

            match request::parse(&mut stream).await {
                Ok(req) => {
                    info!(?req, "incoming request");

                    if req.path != "/api" && !req.path.starts_with("/api/") {
                        response::Response::from_error(
                            response::HttpStatus::NotFound,
                            error::Code::Unknown,
                        )
                        .write(&mut stream)
                        .await
                        .unwrap();
                    } else {
                        match req.method {
                            request::Method::Get => {
                                response::Response::from_error(
                                    response::HttpStatus::Unauthorized,
                                    error::Code::Unknown,
                                )
                                .write(&mut stream)
                                .await
                                .unwrap();
                            }

                            request::Method::Post => {
                                response::Response::new_user(
                                    &p,
                                    "m18".to_string(),
                                    "hi123".to_string(),
                                )
                                .await
                                .write(&mut stream)
                                .await
                                .unwrap();
                            }
                        }
                    }
                }
                Err(e) => {
                    info!(?e, "failed to parse request");
                }
            }
        });
    }
}
