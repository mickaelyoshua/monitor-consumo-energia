use axum::{
    Router,
    routing::{delete, get, post},
};
use sqlx::SqlitePool;
use tower_http::services::ServeDir;

pub mod appliances;
pub mod dashboard;
pub mod history;
pub mod settings;

pub fn create_router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(dashboard::index))
        .route(
            "/appliances",
            get(appliances::list).post(appliances::create),
        )
        .route("/appliances/{id}", delete(appliances::delete))
        .route("/history", get(history::list))
        .route("/history/snapshot", post(history::create_snapshot))
        .route("/settings", get(settings::show))
        .route("/settings/tariff", post(settings::update_tariff))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(pool)
}
