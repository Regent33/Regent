//! What a request is expected to cost, said the way the approval shows it.

use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Cost {
    About(f64),
    /// The price depends on something Regent can't see, so this is the top.
    UpTo(f64),
    Unknown(&'static str),
    /// The owner's own computer makes it.
    Free,
    /// Part of the owner's ChatGPT plan.
    Plan,
}

impl fmt::Display for Cost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let money = |usd: f64| {
            if usd < 0.1 {
                format!("${usd:.3}")
            } else {
                format!("${usd:.2}")
            }
        };
        match self {
            Self::About(usd) => write!(f, "costs about {}", money(*usd)),
            Self::UpTo(usd) => write!(f, "costs up to about {}", money(*usd)),
            Self::Unknown(why) => write!(f, "cost unknown ({why})"),
            Self::Free => write!(f, "free, made on your own computer"),
            Self::Plan => write!(
                f,
                "part of your ChatGPT plan, it uses some of its Codex limit"
            ),
        }
    }
}

pub(super) const NO_PRICE: &str = "the provider publishes no price";
const BY_TOKEN: &str = "this model is charged by token";

/// OpenAI prices a picture by token, but its guide lists what one comes to
/// (read 2026-12-22). Regent doesn't name a quality, so this is the top one. A
/// model or size the guide doesn't list stays unknown.
pub(super) fn openai_picture(model: &str, size: Option<&str>) -> Cost {
    match (model, size) {
        ("gpt-image-2", Some("1024x1024")) => Cost::UpTo(0.211),
        ("gpt-image-2", Some("1024x1536" | "1536x1024")) => Cost::UpTo(0.165),
        _ => Cost::Unknown("OpenAI charges by token"),
    }
}

/// The one price all `prices` agree on, else the highest.
pub(super) fn top(prices: &[f64]) -> Option<Cost> {
    let highest = prices.iter().copied().reduce(f64::max)?;
    let same = prices.iter().all(|p| (p - highest).abs() < 1e-9);
    Some(if same {
        Cost::About(highest)
    } else {
        Cost::UpTo(highest)
    })
}

/// A clip's price from OpenRouter's `pricing_skus`: a map of names such as
/// `duration_seconds_with_audio_720p` to a price for one second.
// ponytail: reads the per-second names OpenRouter used on 2026-12-22. A charge
// for an input picture isn't added, and a name it doesn't know leaves the cost
// unknown rather than wrong.
pub(super) fn clip_cost(skus: &Value, seconds: u64, resolution: Option<&str>) -> Cost {
    const SIZES: [&str; 8] = ["360p", "480p", "720p", "768p", "1080p", "2k", "4k", "1440p"];
    const NOT_OUTPUT: [&str; 4] = ["input", "reference", "continuation", "megapixel"];
    let price = |v: &Value| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok());
    let empty = serde_json::Map::new();
    let skus = skus.as_object().unwrap_or(&empty);
    let rates: Vec<(Option<&str>, f64)> = skus
        .iter()
        .filter(|(name, _)| {
            name.contains("second") && !NOT_OUTPUT.iter().any(|word| name.contains(word))
        })
        .filter_map(|(name, value)| {
            let per_dollar = if name.starts_with("cents_") {
                100.0
            } else {
                1.0
            };
            let size = name.split('_').find(|part| SIZES.contains(part));
            Some((size, price(value)? / per_dollar))
        })
        .collect();
    let wanted = resolution.map(str::to_lowercase);
    let of = |size: Option<&str>| -> Vec<f64> {
        let same = rates.iter().filter(|(s, _)| *s == size);
        same.map(|(_, rate)| *rate).collect()
    };
    let mut matching = of(wanted.as_deref());
    if matching.is_empty() {
        matching = of(None);
    }
    if matching.is_empty() {
        matching = rates.iter().map(|(_, rate)| *rate).collect();
    }
    let least = skus
        .get("minimum_cents_per_generation")
        .and_then(price)
        .map_or(0.0, |cents| cents / 100.0);
    let totals: Vec<f64> = matching
        .iter()
        .map(|rate| (rate * seconds as f64).max(least))
        .collect();
    let by_token = skus.keys().any(|name| name.contains("tokens"));
    top(&totals).unwrap_or(Cost::Unknown(if by_token { BY_TOKEN } else { NO_PRICE }))
}

/// An image's price from OpenRouter's list of who serves the model. Only a
/// price per image says what one costs.
pub(super) fn image_cost(endpoints: &Value) -> Cost {
    let lines: Vec<&Value> = endpoints
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["pricing"].as_array())
        .flatten()
        .filter(|line| line["billable"] == "output_image")
        .collect();
    let per_image: Vec<f64> = lines
        .iter()
        .filter(|line| line["unit"] == "image")
        .filter_map(|line| line["cost_usd"].as_f64())
        .collect();
    if per_image.len() < lines.len() || lines.is_empty() {
        let by_token = lines.iter().any(|line| line["unit"] == "token");
        return Cost::Unknown(if by_token { BY_TOKEN } else { NO_PRICE });
    }
    top(&per_image).unwrap_or(Cost::Unknown(NO_PRICE))
}
