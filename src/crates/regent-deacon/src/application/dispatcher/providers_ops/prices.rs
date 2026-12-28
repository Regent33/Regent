//! `providers.prices`: what a model costs, in dollars for a million tokens read
//! and written, by provider name and model id. OpenRouter is the one provider
//! that publishes this: its list is public, so no key goes along. Asked at most
//! once a day; when it doesn't answer, no prices are shown.

use super::Dispatcher;
use crate::domain::config::ProviderKind;
use crate::domain::entities::{RpcRequest, ok_response};
use regent_providers::factory::openai_style_base;
use serde_json::{Map, Value, json};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const KEEP: Duration = Duration::from_secs(24 * 3600);
static KEPT: Mutex<Option<(Instant, String, Value)>> = Mutex::new(None);

impl Dispatcher {
    pub(in crate::application::dispatcher) fn providers_prices(&self, req: RpcRequest) {
        let cfg = self.config_snapshot().unwrap_or_default();
        let mine: Vec<(String, String)> = cfg
            .providers
            .iter()
            .filter(|(_, spec)| spec.kind == ProviderKind::OpenRouter)
            .filter_map(|(name, spec)| {
                let base = openai_style_base(spec.kind, spec.base_url.as_deref())?;
                Some((name.clone(), format!("{base}/models")))
            })
            .collect();
        let out_tx = self.out_tx.clone();
        // Detached: it waits on the network.
        tokio::spawn(async move {
            let mut all = Map::new();
            for (name, url) in mine {
                if let Some(prices) = prices_at(&url).await {
                    all.insert(name, prices);
                }
            }
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, Value::Object(all))) {
                out_tx.send(line).ok();
            }
        });
    }
}

async fn prices_at(url: &str) -> Option<Value> {
    let kept = KEPT.lock().ok()?.clone();
    if let Some((at, from, prices)) = kept
        && from == url
        && at.elapsed() < KEEP
    {
        return Some(prices);
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .ok()?;
    let reply = client.get(url).send().await.ok()?;
    let prices = read_prices(&reply.error_for_status().ok()?.json().await.ok()?);
    *KEPT.lock().ok()? = Some((Instant::now(), url.to_owned(), prices.clone()));
    Some(prices)
}

/// `{"data": [{"id", "pricing": {"prompt": "0.00000125", …}}]}`, dollars for one
/// token, to `{id: [1.25, 10]}`. A price that varies (`-1`) is left out.
fn read_prices(list: &Value) -> Value {
    let per_million = |model: &Value, what: &str| {
        let one: f64 = model["pricing"][what].as_str()?.parse().ok()?;
        (one >= 0.0).then(|| (one * 1e10).round() / 1e4)
    };
    let models = list["data"].as_array().map(Vec::as_slice);
    let prices = models.unwrap_or_default().iter().filter_map(|m| {
        let both = [per_million(m, "prompt")?, per_million(m, "completion")?];
        Some((m["id"].as_str()?.to_owned(), json!(both)))
    });
    Value::Object(prices.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_is_told_for_a_million_tokens() {
        let list = json!({"data": [
            {"id": "openai/gpt-6.1-terra", "pricing": {"prompt": "0.00000125", "completion": "0.00001"}},
            {"id": "a/free", "pricing": {"prompt": "0", "completion": "0"}},
            {"id": "openrouter/auto", "pricing": {"prompt": "-1", "completion": "-1"}},
            {"id": "no/price"},
        ]});
        assert_eq!(
            read_prices(&list),
            json!({"openai/gpt-6.1-terra": [1.25, 10.0], "a/free": [0.0, 0.0]})
        );
        assert_eq!(read_prices(&json!("not a list")), json!({}));
    }
}
