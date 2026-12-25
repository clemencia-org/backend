use axum::response::IntoResponse;
use dotenv::dotenv;
use models::course::Course;
use state::State;
use tracing::debug;

mod entities {
    pub mod block;
    pub mod course;
    pub mod course_item;
    pub mod enrollment;
    pub mod refresh_token;
    pub mod user;
}
mod models {
    pub mod block;
    pub mod course;
    pub mod course_item;
    pub mod enrollment;
    pub mod refresh_token;
    pub mod user;
}
mod auth_token;
mod error;
mod handlers {
    pub mod get;
    pub mod post;
}
mod languages;
mod state;
mod storage;
mod validated;

static DEFAULT_PORT: &str = "8080";
static DEFAULT_ADDR: &str = "0.0.0.0";

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenv().ok();

    let mut opt = sea_orm::ConnectOptions::new(
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
    );
    opt.max_connections(1);
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let storage = storage::init();

    let db = sea_orm::Database::connect(opt)
        .await
        .expect("Failed to connect to database");

    // Register default courses
    for course in Course::get_defaults() {
        let _ = course.clone().register_in_db(&db).await.inspect_err(|e| {
            debug!(
                "Could not register default course {:?}-{:?}: {e}",
                course.to, course.from
            )
        });
    }

    // Get address from cmdline if provided
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_ADDR.to_string());

    // Get port from cmdline if provided
    let port: u16 = std::env::args()
        .nth(2)
        .unwrap_or_else(|| DEFAULT_PORT.to_string())
        .parse()
        .unwrap();

    let state = State {
        db,
        secret,
        storage,
    };
    let router = axum::Router::new()
        .route(
            "/api/auth/register",
            axum::routing::post(handlers::post::auth::register),
        )
        .route(
            "/api/auth/login",
            axum::routing::post(handlers::post::auth::login),
        )
        .route(
            "/api/auth/refresh{id}",
            axum::routing::post(handlers::post::auth::refresh),
        )
        .route(
            "/api/auth/logout",
            axum::routing::post(handlers::post::auth::logout),
        )
        .route("/api/user/{id}", axum::routing::get(handlers::get::user))
        .route("/api/me", axum::routing::get(handlers::get::me))
        .route(
            "/api/course/{slug}",
            axum::routing::get(handlers::get::course),
        )
        .route(
            "/api/enroll/{slug}",
            axum::routing::post(handlers::post::enroll),
        )
        .route(
            "/api/image/{course}/{item}/{id}",
            axum::routing::get(handlers::get::image),
        )
        .route(
            "/api/audio/{course}/{item}/{id}",
            axum::routing::get(handlers::get::audio),
        )
        .fallback(fallback)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("{addr}:{port}"))
        .await
        .unwrap();

    axum::serve(listener, router).await.unwrap();
}

async fn fallback(_: axum::http::Uri) -> impl IntoResponse {
    error::Code::InvalidEndpoint
}
