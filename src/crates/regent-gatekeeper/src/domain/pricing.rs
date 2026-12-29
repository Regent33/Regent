//! Jev's list price, for when a backend does not report the cost itself
//! (OpenRouter returns `usage.cost`; TypeSafe direct returns tokens only).

/// USD per million input tokens (jev-1.13, both routes). Output is free.
pub const USD_PER_MILLION_INPUT: f64 = 0.042;

#[must_use]
pub fn cost_usd(input_tokens: u32) -> f64 {
    f64::from(input_tokens) * USD_PER_MILLION_INPUT / 1_000_000.0
}

#[cfg(test)]
#[path = "tests/pricing.rs"]
mod tests;
