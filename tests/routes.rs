use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::sqlite::SqlitePoolOptions;
use tower::ServiceExt;

use monitor_consumo_energia::routes;

/// Create an in-memory SQLite pool with migrations applied.
async fn setup_pool() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("failed to create in-memory pool");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("failed to run migrations");

    pool
}

/// Read the full response body as a String.
async fn body_string(body: Body) -> String {
    let bytes = body.collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

// -- Dashboard --

#[tokio::test]
async fn test_dashboard_empty() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_string(response.into_body()).await;
    assert!(html.contains("Dashboard"), "page should contain Dashboard heading");
    assert!(html.contains("<strong>0</strong>"), "appliance count should be 0");
    assert!(html.contains("Nenhum aparelho cadastrado"), "should show empty state message");
}

// -- Appliances --

#[tokio::test]
async fn test_list_appliances_empty() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(Request::get("/appliances").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_create_appliance_returns_row() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(
            Request::post("/appliances")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(
                    "name=Chuveiro&power_watts=5500&daily_usage_minutes=10",
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_string(response.into_body()).await;
    assert!(html.contains("Chuveiro"), "response should contain the appliance name");
    assert!(html.contains("5500 W"), "response should contain the wattage");
}

#[tokio::test]
async fn test_delete_appliance() {
    let pool = setup_pool().await;

    // First create an appliance directly in DB so we know the id.
    sqlx::query("INSERT INTO appliances (name, power_watts, daily_usage_minutes) VALUES ('Teste', 100, 60)")
        .execute(&pool)
        .await
        .unwrap();

    let app = routes::create_router(pool);

    let response = app
        .oneshot(
            Request::delete("/appliances/1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

// -- Dashboard with data --

#[tokio::test]
async fn test_dashboard_after_create() {
    let pool = setup_pool().await;

    // Insert an appliance so the dashboard has data to render.
    sqlx::query("INSERT INTO appliances (name, power_watts, daily_usage_minutes) VALUES ('Chuveiro', 5500, 10)")
        .execute(&pool)
        .await
        .unwrap();

    let app = routes::create_router(pool);

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_string(response.into_body()).await;
    assert!(html.contains("<strong>1</strong>"), "appliance count should be 1");
    assert!(html.contains("Chuveiro"), "ranking should contain appliance name");
    assert!(html.contains("R$"), "ranking should show cost in R$");
}

// -- Settings --

#[tokio::test]
async fn test_get_settings() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(Request::get("/settings").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_string(response.into_body()).await;
    // Default tariff is 65600 → R$ 0,656
    assert!(html.contains("0,656"), "should show default tariff value");
}

#[tokio::test]
async fn test_update_tariff() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(
            Request::post("/settings/tariff")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("tariff_cents_per_kwh=70000"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_string(response.into_body()).await;
    assert!(html.contains("atualizada"), "should confirm tariff was updated");
    assert!(html.contains("0,700"), "should show new tariff value");
}

// -- History --

#[tokio::test]
async fn test_get_history_empty() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(Request::get("/history").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_create_snapshot() {
    let pool = setup_pool().await;

    // Need at least one appliance for a meaningful snapshot.
    sqlx::query("INSERT INTO appliances (name, power_watts, daily_usage_minutes) VALUES ('Lâmpada', 100, 120)")
        .execute(&pool)
        .await
        .unwrap();

    let app = routes::create_router(pool);

    let response = app
        .oneshot(
            Request::post("/history/snapshot")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_string(response.into_body()).await;
    // Snapshot row should contain the current year-month and kWh.
    assert!(html.contains("2026-"), "snapshot should contain current year");
    assert!(html.contains("kWh"), "snapshot should contain kWh display");
    assert!(html.contains("R$"), "snapshot should contain cost display");
}

// -- Static files --

#[tokio::test]
async fn test_static_files_served() {
    let pool = setup_pool().await;
    let app = routes::create_router(pool);

    let response = app
        .oneshot(
            Request::get("/static/style.css")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
