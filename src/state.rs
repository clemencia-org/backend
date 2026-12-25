#[derive(Clone)]
pub struct State {
    pub db: sea_orm::DatabaseConnection,
    pub secret: String,
}
