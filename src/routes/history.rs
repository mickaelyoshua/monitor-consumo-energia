use askama::Template;
use askama_web::WebTemplate;
use axum::extract::State;
use chrono::Local;
use sqlx::SqlitePool;
use tracing::info;

use crate::{calc, db, errors::AppError, models::SnapshotDisplay};

#[derive(Template, WebTemplate)]
#[template(path = "history.html")]
pub struct HistoryTemplate {
    pub snapshots: Vec<SnapshotDisplay>,
}

#[derive(Template, WebTemplate)]
#[template(path = "partials/snapshot_list.html")]
pub struct SnapshotListTemplate {
    pub snapshots: Vec<SnapshotDisplay>,
}

pub async fn list(State(pool): State<SqlitePool>) -> Result<HistoryTemplate, AppError> {
    let snapshots = db::list_snapshots(&pool).await?;

    let max_kwh = snapshots
        .iter()
        .map(|s| s.total_kwh)
        .fold(0.0_f64, f64::max);

    let snapshots: Vec<SnapshotDisplay> = snapshots
        .iter()
        .map(|s| {
            let bar_percent = if max_kwh > 0. {
                (s.total_kwh / max_kwh * 100.) as u32
            } else {
                0
            };

            SnapshotDisplay {
                month: s.month.clone(),
                total_kwh_display: format!("{:.2}", s.total_kwh),
                total_cost_display: calc::format_cost(s.total_cost_cents),
                bar_percent,
            }
        })
        .collect();

    Ok(HistoryTemplate { snapshots })
}

pub async fn create_snapshot(
    State(pool): State<SqlitePool>,
) -> Result<SnapshotListTemplate, AppError> {
    let appliances = db::list_appliances(&pool).await?;
    let settings = db::get_settings(&pool).await?;

    let enriched = calc::enrich_appliances(&appliances, settings.tariff_cents_per_kwh);

    let total_kwh: f64 = enriched.iter().map(|a| a.monthly_kwh).sum();
    let total_cost_cents: i64 = enriched.iter().map(|a| a.monthly_cost_cents).sum();

    let month = Local::now().format("%Y-%m").to_string();

    db::save_snapshot(&pool, &month, total_kwh, total_cost_cents).await?;
    info!(%month, total_kwh, total_cost_cents, "monthly snapshot saved");

    // Re-fetch all snapshots so the HTMX response replaces the full list
    // with correct relative bar widths and no duplicates.
    let snapshots = db::list_snapshots(&pool).await?;

    let max_kwh = snapshots
        .iter()
        .map(|s| s.total_kwh)
        .fold(0.0_f64, f64::max);

    let snapshots: Vec<SnapshotDisplay> = snapshots
        .iter()
        .map(|s| {
            let bar_percent = if max_kwh > 0. {
                (s.total_kwh / max_kwh * 100.) as u32
            } else {
                0
            };

            SnapshotDisplay {
                month: s.month.clone(),
                total_kwh_display: format!("{:.2}", s.total_kwh),
                total_cost_display: calc::format_cost(s.total_cost_cents),
                bar_percent,
            }
        })
        .collect();

    Ok(SnapshotListTemplate { snapshots })
}
