//! Household energy consumption monitor.
//!
//! Users register appliances with their power rating and daily usage time.
//! The system calculates consumption (kWh), estimated cost (R$), a spending
//! ranking, saving tips, and month-over-month comparisons.
//!
//! - [`models`] — domain types and form inputs
//! - [`db`] — SQLite queries (async, via SQLx)
//! - [`calc`] — pure calculation and formatting functions
//! - [`errors`] — unified error type mapped to HTML responses
//! - [`routes`] — Axum handlers returning server-rendered HTML + HTMX fragments

pub mod calc;
pub mod db;
pub mod errors;
pub mod models;
pub mod routes;
