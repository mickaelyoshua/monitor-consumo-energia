use serde::Deserialize;
use sqlx::FromRow;

/// Appliance stored in the database.
#[derive(Debug, FromRow)]
pub struct Appliance {
    pub id: i64,
    pub name: String,
    pub power_watts: i64,
    pub daily_usage_minutes: i64,
    pub created_at: String,
}

/// From input when creating a new appliance.
#[derive(Debug, Deserialize)]
pub struct NewAppliance {
    pub name: String,
    pub power_watts: i64,
    pub daily_usage_minutes: i64,
}

/// Monthly consumption snapshots.
#[derive(Debug, FromRow)]
pub struct MonthlySnapshot {
    pub id: i64,
    pub month: String,
    pub total_kwh: f64,
    pub total_cost_cents: i64,
    pub created_at: String,
}

/// Global setting (single row, id always = 1).
#[derive(Debug, FromRow)]
pub struct Settings {
    pub id: i64,
    pub tariff_cents_per_kwh: i64,
}

/// From input when updating the tariff.
#[derive(Debug, Deserialize)]
pub struct UpdateTariff {
    pub tariff_cents_per_kwh: i64,
}

/// Appliance enriched with calculated consumption fields.
/// Used in template - not stored in the database.
pub struct ApplianceWithConsumption {
    pub id: i64,
    pub name: String,
    pub power_watts: i64,
    pub daily_usage_minutes: i64,
    pub daily_kwh: f64,
    pub monthly_kwh: f64,
    pub monthly_cost_cents: i64,
}

/// Appliance data formatted for display in the ranking table.
pub struct RankingItem {
    pub name: String,
    pub power_watts: i64,
    pub daily_usage_minutes: i64,
    pub monthly_kwh_display: String,
    pub monthly_cost_display: String,
}

/// Monthly snapshot formatted for display.
pub struct SnapshotDisplay {
    pub month: String,
    pub total_kwh_display: String,
    pub total_cost_display: String,
    pub bar_percent: u32,
}
