use sqlx::sqlite::SqlitePoolOptions;

pub mod calc;
pub mod db;
pub mod errors;
pub mod models;
pub mod routes;

#[tokio::main]
async fn main() {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite://data.db?mode=rwc")
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let app = routes::create_router(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind to port 3000");

    println!("Servidor rodando em http://localhost:3000");

    axum::serve(listener, app).await.expect("Server error");
}
