use askama::Template;
use askama_web::WebTemplate;
use axum::{
    Form,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::SqlitePool;
use tracing::info;

use crate::{
    db,
    errors::AppError,
    models::{Appliance, NewAppliance},
};

#[derive(Template, WebTemplate)]
#[template(path = "appliances.html")]
pub struct AppliancesTemplate {
    pub appliances: Vec<Appliance>,
}

#[derive(Template, WebTemplate)]
#[template(path = "partials/appliance_row.html")]
pub struct ApplianceRowTemplate {
    pub appliance: Appliance,
}

pub async fn list(State(pool): State<SqlitePool>) -> Result<AppliancesTemplate, AppError> {
    let appliances = db::list_appliances(&pool).await?;
    Ok(AppliancesTemplate { appliances })
}

pub async fn create(
    State(pool): State<SqlitePool>,
    Form(input): Form<NewAppliance>,
) -> Result<ApplianceRowTemplate, AppError> {
    let appliance = db::create_appliance(&pool, &input).await?;
    info!(id = appliance.id, name = %appliance.name, "appliance created");
    Ok(ApplianceRowTemplate { appliance })
}

pub async fn delete(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    db::delete_appliance(&pool, id).await?;
    info!(id, "appliance deleted");
    Ok(StatusCode::OK)
}
