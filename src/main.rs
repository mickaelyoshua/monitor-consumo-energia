use monitor_consumo_energia::routes;
use sqlx::sqlite::SqlitePoolOptions;
use tracing::{error, info};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite://data.db?mode=rwc")
        .await
        .unwrap_or_else(|e| {
            error!(error = %e, "failed to connect to database");
            std::process::exit(1);
        });

    info!("connected to SQLite database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap_or_else(|e| {
            error!(error = %e, "failed to run migrations");
            std::process::exit(1);
        });

    info!("database migrations applied");

    let app = routes::create_router(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap_or_else(|e| {
            error!(error = %e, "failed to bind to port 3000");
            std::process::exit(1);
        });

    info!("server listening on http://localhost:3000");

    axum::serve(listener, app).await.unwrap_or_else(|e| {
        error!(error = %e, "server crashed");
        std::process::exit(1);
    });
}
