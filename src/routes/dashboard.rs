use askama::Template;
use askama_web::WebTemplate;
use axum::extract::State;
use sqlx::SqlitePool;

use crate::{calc, db, errors::AppError, models::RankingItem};

#[derive(Template, WebTemplate)]
#[template(path = "dashboard.html")]
pub struct DashboardTemplate {
    pub appliance_count: usize,
    pub total_monthly_kwh: String,
    pub total_monthly_cost: String,
    pub ranking: Vec<RankingItem>,
    pub tips: Vec<String>,
}

pub async fn index(State(pool): State<SqlitePool>) -> Result<DashboardTemplate, AppError> {
    let appliances = db::list_appliances(&pool).await?;
    let settings = db::get_settings(&pool).await?;

    let enriched = calc::enrich_appliances(&appliances, settings.tariff_cents_per_kwh);

    let appliance_count = enriched.len();

    let total_monthly_kwh: f64 = enriched.iter().map(|a| a.monthly_kwh).sum();
    let total_monthly_cost_cents: i64 = enriched.iter().map(|a| a.monthly_cost_cents).sum();

    // Sort by monthly_kwh descending for ranking.
    // NaN is impossible here (values derive from integer watts × minutes),
    // so partial_cmp always returns Some.
    let mut sorted = enriched;
    sorted.sort_by(|a, b| {
        b.monthly_kwh
            .partial_cmp(&a.monthly_kwh)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let ranking: Vec<RankingItem> = sorted
        .iter()
        .map(|a| RankingItem {
            name: a.name.clone(),
            power_watts: a.power_watts,
            daily_usage_minutes: a.daily_usage_minutes,
            monthly_kwh_display: format!("{:.2}", a.monthly_kwh),
            monthly_cost_display: calc::format_cost(a.monthly_cost_cents),
        })
        .collect();

    let tips = calc::generate_tips(&sorted);

    Ok(DashboardTemplate {
        appliance_count,
        total_monthly_kwh: format!("{:.2}", total_monthly_kwh),
        total_monthly_cost: calc::format_cost(total_monthly_cost_cents),
        ranking,
        tips,
    })
}
