//! Live daily gold (XAU -> 24k/21k/18k) and currency rates relative to any chosen base currency,
//! cached locally so values appear instantly on startup even before the network responds.
use crate::Post;
use serde::{Deserialize, Serialize};
use smooth_core::config::{BaseCurrency, GoldKarat};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    /// Units of each currency per 1 USD (from `open.er-api.com/v6/latest/USD`).
    pub per_usd: BTreeMap<String, f64>,
    /// Spot gold price in USD per troy ounce.
    pub gold_usd_oz: Option<f64>,
    pub updated_at: i64,
}

impl Rates {
    pub fn has_any(&self) -> bool {
        !self.per_usd.is_empty() || self.gold_usd_oz.is_some()
    }

    /// Value of 1 unit of `from` expressed in `to` (e.g. `convert("USD", BaseCurrency::Egp)`).
    pub fn convert(&self, from: &str, to: BaseCurrency) -> Option<f64> {
        let to_code = to.code();
        if from == to_code {
            return Some(1.0);
        }
        let from_per_usd = if from == "USD" { 1.0 } else { *self.per_usd.get(from)? };
        let to_per_usd = if to_code == "USD" { 1.0 } else { *self.per_usd.get(to_code)? };
        (from_per_usd > 0.0 && to_per_usd > 0.0).then_some(to_per_usd / from_per_usd)
    }

    /// Gold price per gram for the selected karat expressed in `to`.
    pub fn gold_price(&self, to: BaseCurrency, karat: GoldKarat) -> Option<f64> {
        let oz = self.gold_usd_oz?;
        let usd_to_target = self.convert("USD", to)?;
        Some((oz / 31.103_476_8) * usd_to_target * karat.factor())
    }
}

fn cache_path() -> PathBuf {
    crate::util::data_dir().join("rates.json")
}

pub fn load_cache() -> Option<Rates> {
    let text = std::fs::read_to_string(cache_path()).ok()?;
    let r: Rates = serde_json::from_str(&text).ok()?;
    r.has_any().then_some(r)
}

fn save_cache(r: &Rates) {
    if let Ok(json) = serde_json::to_string_pretty(r) {
        let path = cache_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, json);
    }
}

/// Fetches currency rates (`open.er-api.com`) and gold spot price (`api.gold-api.com`).
pub fn fetch() -> Option<Rates> {
    let mut r = Rates::default();
    if let Ok(body) = crate::web::get("https://open.er-api.com/v6/latest/USD") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(obj) = v.get("rates").and_then(|x| x.as_object()) {
                for code in ["EGP", "SAR", "AED", "KWD", "QAR", "EUR", "USD"] {
                    if let Some(val) = obj.get(code).and_then(|x| x.as_f64()).filter(|x| *x > 0.0) {
                        r.per_usd.insert(code.into(), val);
                    }
                }
            }
        }
    }
    if let Ok(body) = crate::web::get("https://api.gold-api.com/price/XAU") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(usd_oz) = v.get("price").and_then(|x| x.as_f64()).filter(|x| *x > 0.0) {
                r.gold_usd_oz = Some(usd_oz);
            }
        }
    }
    if r.has_any() {
        r.updated_at = crate::util::local_now();
        save_cache(&r);
        Some(r)
    } else {
        None
    }
}

/// Loads cached rates immediately, then fetches fresh values every 30 minutes.
pub fn start(post: Post<Rates>) {
    if let Some(cached) = load_cache() {
        post(cached);
    }
    crate::util::thread("rates", move || loop {
        if let Some(r) = fetch() {
            post(r);
        }
        std::thread::sleep(Duration::from_secs(30 * 60));
    });
}
