use axum::{
    Router,
    routing::{delete, get, post},
};
use sqlx::SqlitePool;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

pub mod appliances;
pub mod dashboard;
pub mod history;
pub mod settings;

/// Build the application router with all routes, static file serving, and shared DB pool.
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
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}
