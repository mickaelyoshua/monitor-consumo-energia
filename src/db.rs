//! Database queries. Each function takes a shared [`SqlitePool`] reference
//! and maps rows to domain types via [`sqlx::FromRow`].

use sqlx::SqlitePool;

use crate::models::{Appliance, MonthlySnapshot, NewAppliance, Settings};

pub async fn list_appliances(pool: &SqlitePool) -> Result<Vec<Appliance>, sqlx::Error> {
    sqlx::query_as::<_, Appliance>("SELECT * FROM appliances ORDER BY id;")
        .fetch_all(pool)
        .await
}

pub async fn create_appliance(
    pool: &SqlitePool,
    input: &NewAppliance,
) -> Result<Appliance, sqlx::Error> {
    sqlx::query_as::<_, Appliance>(
        "INSERT INTO appliances (name, power_watts, daily_usage_minutes) VALUES (?, ?, ?) RETURNING *;",
    )
        .bind(&input.name)
        .bind(input.power_watts)
        .bind(input.daily_usage_minutes)
        .fetch_one(pool)
        .await
}

pub async fn delete_appliance(pool: &SqlitePool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM appliances WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_settings(pool: &SqlitePool) -> Result<Settings, sqlx::Error> {
    sqlx::query_as::<_, Settings>("SELECT * FROM settings WHERE id = 1")
        .fetch_one(pool)
        .await
}

pub async fn update_tariff(pool: &SqlitePool, cents: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE settings SET tariff_cents_per_kwh = ? WHERE id = 1")
        .bind(cents)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_snapshots(pool: &SqlitePool) -> Result<Vec<MonthlySnapshot>, sqlx::Error> {
    sqlx::query_as::<_, MonthlySnapshot>("SELECT * FROM monthly_snapshots ORDER BY month DESC")
        .fetch_all(pool)
        .await
}

/// Save (or overwrite) a monthly snapshot. If a snapshot for the given month
/// already exists, the totals are replaced via `ON CONFLICT ... DO UPDATE`.
pub async fn save_snapshot(
    pool: &SqlitePool,
    month: &str,
    total_kwh: f64,
    total_cost_cents: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO monthly_snapshots (month, total_kwh, total_cost_cents) VALUES (?, ?, ?)
        ON CONFLICT(month) DO UPDATE SET total_kwh = excluded.total_kwh, total_cost_cents = excluded.total_cost_cents;",
    )
        .bind(month)
        .bind(total_kwh)
        .bind(total_cost_cents)
        .execute(pool)
        .await?;
    Ok(())
}
