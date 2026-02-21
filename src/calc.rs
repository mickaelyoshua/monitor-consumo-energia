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

/// Calculate cost in centavos from kWh and tariff.
///
/// The tariff is stored as centavos-per-kWh × 1000 so that sub-centavo
/// precision is kept without floats (e.g. 65600 = R$ 0.656/kWh).
/// Dividing by 1000 here converts back to actual centavos.
pub fn cost_cents(kwh: f64, tariff_cents_per_kwh: i64) -> i64 {
    (kwh * tariff_cents_per_kwh as f64 / 1_000.).round() as i64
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
///
/// Tips are matched by Portuguese appliance names (case-insensitive), so new
/// rules must use the pt-BR keywords that users are likely to type.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Appliance;

    // -- daily_kwh --

    #[test]
    fn test_daily_kwh_typical_appliance() {
        // 100W bulb running 60min = (100*60/60)/1000 = 0.1 kWh
        let result = daily_kwh(100, 60);
        assert!((result - 0.1).abs() < 1e-9, "expected 0.1, got {result}");
    }

    #[test]
    fn test_daily_kwh_high_power_short_use() {
        // 5500W shower running 10min = (5500*10/60)/1000 ≈ 0.9167 kWh
        let result = daily_kwh(5500, 10);
        let expected = 5500.0 * 10.0 / 60.0 / 1000.0;
        assert!(
            (result - expected).abs() < 1e-9,
            "expected {expected}, got {result}"
        );
    }

    #[test]
    fn test_daily_kwh_zero_inputs() {
        assert_eq!(daily_kwh(0, 60), 0.0);
        assert_eq!(daily_kwh(100, 0), 0.0);
        assert_eq!(daily_kwh(0, 0), 0.0);
    }

    // -- monthly_kwh --

    #[test]
    fn test_monthly_kwh_multiplies_by_30() {
        assert!((monthly_kwh(1.0) - 30.0).abs() < 1e-9);
        assert!((monthly_kwh(0.0) - 0.0).abs() < 1e-9);
        assert!((monthly_kwh(0.5) - 15.0).abs() < 1e-9);
    }

    // -- cost_cents --

    #[test]
    fn test_cost_cents_typical_tariff() {
        // Default tariff: 65600 internal units = R$ 0.656/kWh
        // 27.5 kWh * R$ 0.656 = R$ 18.04 = 1804 cents
        let result = cost_cents(27.5, 65600);
        assert_eq!(result, 1804, "27.5 kWh at R$0.656/kWh should be 1804 cents (R$18,04)");
    }

    #[test]
    fn test_cost_cents_zero_kwh() {
        assert_eq!(cost_cents(0.0, 65600), 0);
    }

    // -- enrich_appliances --

    #[test]
    fn test_enrich_appliances_single() {
        let appliances = vec![Appliance {
            id: 1,
            name: "Lâmpada".to_string(),
            power_watts: 100,
            daily_usage_minutes: 60,
            created_at: "2026-01-01".to_string(),
        }];

        let result = enrich_appliances(&appliances, 65600);

        assert_eq!(result.len(), 1);
        let a = &result[0];
        assert_eq!(a.id, 1);
        assert_eq!(a.name, "Lâmpada");
        assert!((a.daily_kwh - 0.1).abs() < 1e-9);
        assert!((a.monthly_kwh - 3.0).abs() < 1e-9);
    }

    #[test]
    fn test_enrich_appliances_empty() {
        let result = enrich_appliances(&[], 65600);
        assert!(result.is_empty());
    }

    // -- generate_tips --

    #[test]
    fn test_generate_tips_high_power_long_use() {
        let appliances = vec![ApplianceWithConsumption {
            id: 1,
            name: "Ferro de passar".to_string(),
            power_watts: 1200,
            daily_usage_minutes: 60,
            daily_kwh: 1.2,
            monthly_kwh: 36.0,
            monthly_cost_cents: 2362,
        }];

        let tips = generate_tips(&appliances);
        assert!(
            tips.iter().any(|t| t.contains("Tente reduzir")),
            "expected high-power tip, got: {tips:?}"
        );
    }

    #[test]
    fn test_generate_tips_shower() {
        let appliances = vec![ApplianceWithConsumption {
            id: 1,
            name: "Chuveiro Elétrico".to_string(),
            power_watts: 5500,
            daily_usage_minutes: 20,
            daily_kwh: 1.833,
            monthly_kwh: 55.0,
            monthly_cost_cents: 3608,
        }];

        let tips = generate_tips(&appliances);
        assert!(
            tips.iter().any(|t| t.contains("banho") || t.contains("Banhos")),
            "expected shower tip, got: {tips:?}"
        );
    }

    #[test]
    fn test_generate_tips_air_conditioner() {
        let appliances = vec![ApplianceWithConsumption {
            id: 1,
            name: "Ar Condicionado".to_string(),
            power_watts: 1400,
            daily_usage_minutes: 480,
            daily_kwh: 11.2,
            monthly_kwh: 336.0,
            monthly_cost_cents: 22042,
        }];

        let tips = generate_tips(&appliances);
        assert!(
            tips.iter().any(|t| t.contains("23°C")),
            "expected AC tip, got: {tips:?}"
        );
    }

    #[test]
    fn test_generate_tips_computer_long_use() {
        let appliances = vec![ApplianceWithConsumption {
            id: 1,
            name: "Computador".to_string(),
            power_watts: 300,
            daily_usage_minutes: 600,
            daily_kwh: 3.0,
            monthly_kwh: 90.0,
            monthly_cost_cents: 5904,
        }];

        let tips = generate_tips(&appliances);
        assert!(
            tips.iter().any(|t| t.contains("suspensão")),
            "expected PC tip, got: {tips:?}"
        );
    }

    #[test]
    fn test_generate_tips_fridge() {
        let appliances = vec![ApplianceWithConsumption {
            id: 1,
            name: "Geladeira".to_string(),
            power_watts: 150,
            daily_usage_minutes: 1440,
            daily_kwh: 3.6,
            monthly_kwh: 108.0,
            monthly_cost_cents: 7085,
        }];

        let tips = generate_tips(&appliances);
        assert!(
            tips.iter().any(|t| t.contains("alimentos quentes")),
            "expected fridge tip, got: {tips:?}"
        );
    }

    #[test]
    fn test_generate_tips_no_rules_match() {
        let appliances = vec![ApplianceWithConsumption {
            id: 1,
            name: "Lâmpada LED".to_string(),
            power_watts: 9,
            daily_usage_minutes: 300,
            daily_kwh: 0.045,
            monthly_kwh: 1.35,
            monthly_cost_cents: 89,
        }];

        let tips = generate_tips(&appliances);
        assert_eq!(tips.len(), 1);
        assert!(
            tips[0].contains("eficiente"),
            "expected default efficient message, got: {tips:?}"
        );
    }

    // -- format_cost --

    #[test]
    fn test_format_cost_zero() {
        assert_eq!(format_cost(0), "R$ 0,00");
    }

    #[test]
    fn test_format_cost_typical() {
        assert_eq!(format_cost(1050), "R$ 10,50");
    }

    #[test]
    fn test_format_cost_single_digit_centavos() {
        assert_eq!(format_cost(105), "R$ 1,05");
    }
}
