//! What an answer cost, where the provider says so.

use serde_json::Value;

/// `usage.cost`, in dollars, which OpenRouter sends with every answer. With a
/// key of one's own there it is only their fee, and the rest stands beside it.
/// <https://openrouter.ai/docs/cookbook/administration/usage-accounting>
pub(crate) fn cost_nanos(usage: &Value) -> Option<u64> {
    let dollars = |at: &str| {
        let told = usage.pointer(at).and_then(Value::as_f64);
        told.filter(|n| n.is_finite() && *n >= 0.0)
    };
    let own_key = match usage["is_byok"].as_bool() {
        Some(true) => dollars("/cost_details/upstream_inference_cost").unwrap_or(0.0),
        _ => 0.0,
    };
    Some(((dollars("/cost")? + own_key) * 1e9).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::cost_nanos;
    use serde_json::json;

    #[test]
    fn the_price_is_the_one_the_provider_tells() {
        let of = |usage| cost_nanos(&usage);
        assert_eq!(of(json!({"cost": 0.0123})), Some(12_300_000));
        assert_eq!(of(json!({"cost": 0})), Some(0), "a free model");
        assert_eq!(of(json!({"prompt_tokens": 9})), None, "nobody says");
        assert_eq!(of(json!({"cost": -1.0})), None);
        let details = json!({"upstream_inference_cost": 0.02});
        let own = json!({"cost": 0.001, "is_byok": true, "cost_details": details});
        assert_eq!(of(own), Some(21_000_000), "their fee and the model");
        let theirs = json!({"cost": 0.02, "is_byok": false, "cost_details": details});
        assert_eq!(of(theirs), Some(20_000_000), "never counted twice");
    }
}
