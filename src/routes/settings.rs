use askama::Template;
use askama_web::WebTemplate;
use axum::{Form, extract::State, response::Html};
use sqlx::SqlitePool;

use crate::{db, errors::AppError, models::UpdateTariff};

#[derive(Template, WebTemplate)]
#[template(path = "settings.html")]
pub struct SettingsTemplate {
    pub current_tariff: String,
    pub current_tariff_raw: i64,
}

pub async fn show(State(pool): State<SqlitePool>) -> Result<SettingsTemplate, AppError> {
    let settings = db::get_settings(&pool).await?;

    Ok(SettingsTemplate {
        current_tariff: format_tariff(settings.tariff_cents_per_kwh),
        current_tariff_raw: settings.tariff_cents_per_kwh,
    })
}

pub async fn update_tariff(
    State(pool): State<SqlitePool>,
    Form(input): Form<UpdateTariff>,
) -> Result<Html<String>, AppError> {
    db::update_tariff(&pool, input.tariff_cents_per_kwh).await?;

    Ok(Html(format!(
        "<p>✅ Tarifa atualizada para {}!</p>",
        format_tariff(input.tariff_cents_per_kwh)
    )))
}

/// Format tariff from internal representation to "R$ 0,XXX".
fn format_tariff(cents_per_kwh: i64) -> String {
    let value = cents_per_kwh as f64 / 100_000.;
    format!("R$ {:.3}", value).replace('.', ",")
}
