use crate::models::{Appliance, ApplianceWithConsumption};

/// Calculate daily consumption in kWh.
/// Formula: (watts * minutes / 60) / 1000
pub fn daily_kwh(power_watts: i64, daily_usage_minutes: i64) -> f64 {
    (power_watts as f64 * daily_usage_minutes as f64 / 60.) / 1000.
}

/// Estimate monthly consumption (30 days).
pub fn monthly_kwh(daily: f64) -> f64 {
    daily * 30.
}

/// Calculate cost in cents from kWh and tariff.
pub fn cost_cents(kwh: f64, tariff_cents_per_kwh: i64) -> i64 {
    (kwh * tariff_cents_per_kwh as f64 / 100_000.).round() as i64
}

/// Enrich a list of appliances with calculated consumption fields.
pub fn enrich_appliances(
    appliances: &[Appliance],
    tariff_cents_per_kwh: i64,
) -> Vec<ApplianceWithConsumption> {
    appliances
        .iter()
        .map(|a| {
            let daily = daily_kwh(a.power_watts, a.daily_usage_minutes);
            let monthly = monthly_kwh(daily);
            let cost = cost_cents(monthly, tariff_cents_per_kwh);

            ApplianceWithConsumption {
                id: a.id,
                name: a.name.clone(),
                power_watts: a.power_watts,
                daily_usage_minutes: a.daily_usage_minutes,
                daily_kwh: daily,
                monthly_kwh: monthly,
                monthly_cost_cents: cost,
            }
        })
        .collect()
}

/// Generate personalized energy-saving tips based on appliance usage.
pub fn generate_tips(appliances: &[ApplianceWithConsumption]) -> Vec<String> {
    let mut tips = Vec::new();

    for a in appliances {
        let name = &a.name;
        let minutes = a.daily_usage_minutes;
        let watts = a.power_watts;

        if watts >= 1000 && minutes > 30 {
            tips.push(format!(
                "💡 {} consome {} W e fica ligado {} min/dia. Tente reduzir o tempo de uso.",
                name, watts, minutes
            ));
        }

        let lower = name.to_lowercase();

        if lower.contains("chuveiro") && minutes > 15 {
            tips.push(format!(
                "🚿 Seu banho com {} dura {} min. Banhos de até 10 min economizam bastante.",
                name, minutes
            ));
        }

        if lower.contains("ar condicionado") || lower.contains("ar-condicionado") {
            tips.push(format!(
                "❄️ Mantenha o {} em 23°C e limpe os filtros regularmente.",
                name
            ));
        }

        if (lower.contains("computador") || lower.contains("pc") || lower.contains("notebook"))
            && minutes > 480
        {
            tips.push(format!(
                "💻 {} ligado mais de 8h/dia. Use modo de suspensão quando não estiver usando.",
                name
            ));
        }

        if lower.contains("geladeira") {
            tips.push(format!(
                "🧊 Evite abrir a {} com frequência e não coloque alimentos quentes dentro.",
                name
            ));
        }
    }

    if tips.is_empty() {
        tips.push("✅ Seu consumo parece eficiente! Continue assim.".to_string());
    }

    tips
}

/// Format cents to "R$X,XX".
pub fn format_cost(cents: i64) -> String {
    let reais = cents / 100;
    let centavos = (cents % 100).abs();
    format!("R$ {},{:02}", reais, centavos)
}
