//! vx-data: market data retrieval (Yahoo Finance chart endpoint, CSV fallback)
//! and cleaning. Only real observations are returned; nothing is simulated.

use serde::Serialize;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("invalid ticker '{0}' (allowed: letters, digits, . ^ = -)")]
    BadTicker(String),
    #[error("network/API error: {0}")]
    Network(String),
    #[error("unexpected API response: {0}")]
    Parse(String),
    #[error("CSV error: {0}")]
    Csv(String),
    #[error("too few valid observations ({0}); need at least 50")]
    TooFew(usize),
}

#[derive(Debug, Clone, Serialize)]
pub struct Series {
    pub ticker: String,
    /// "yahoo" or "csv"
    pub source: String,
    pub dates: Vec<String>,
    /// Adjusted close (split/dividend adjusted where Yahoo provides it).
    pub prices: Vec<f64>,
    /// Rows removed during cleaning (missing, non-positive, duplicate dates).
    pub dropped: usize,
}

pub fn validate_ticker(t: &str) -> Result<String, DataError> {
    let t = t.trim().to_uppercase();
    let ok = !t.is_empty()
        && t.len() <= 15
        && t.chars().all(|c| c.is_ascii_alphanumeric() || ".^=-".contains(c));
    if ok { Ok(t) } else { Err(DataError::BadTicker(t)) }
}

/// Clean raw (date, price) rows: drop missing / non-finite / non-positive
/// prices, sort by date, remove duplicate dates. Returns (series, dropped).
pub fn clean(rows: Vec<(String, Option<f64>)>) -> (Vec<(String, f64)>, usize) {
    let total = rows.len();
    let mut good: Vec<(String, f64)> = rows
        .into_iter()
        .filter_map(|(d, p)| p.filter(|v| v.is_finite() && *v > 0.0).map(|v| (d, v)))
        .collect();
    good.sort_by(|a, b| a.0.cmp(&b.0));
    good.dedup_by(|a, b| a.0 == b.0);
    let dropped = total - good.len();
    (good, dropped)
}

fn finish(ticker: String, source: &str, rows: Vec<(String, Option<f64>)>) -> Result<Series, DataError> {
    let (good, dropped) = clean(rows);
    if good.len() < 50 {
        return Err(DataError::TooFew(good.len()));
    }
    let (dates, prices) = good.into_iter().unzip();
    Ok(Series { ticker, source: source.into(), dates, prices, dropped })
}

/// Fetch daily adjusted closes from Yahoo Finance (unofficial public endpoint).
pub async fn fetch_yahoo(ticker: &str, years: u32) -> Result<Series, DataError> {
    let ticker = validate_ticker(ticker)?;
    let years = years.clamp(1, 30);
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?range={}y&interval=1d&events=div%7Csplit",
        ticker.replace('^', "%5E"),
        years
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; VolatilityX/0.1)")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| DataError::Network(e.to_string()))?;
    let resp = client.get(&url).send().await.map_err(|e| DataError::Network(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(DataError::Network(format!("HTTP {} for {}", resp.status(), ticker)));
    }
    let v: serde_json::Value = resp.json().await.map_err(|e| DataError::Parse(e.to_string()))?;
    let res = v["chart"]["result"][0].clone();
    if res.is_null() {
        let msg = v["chart"]["error"]["description"].as_str().unwrap_or("no result");
        return Err(DataError::Parse(msg.to_string()));
    }
    let offset = res["meta"]["gmtoffset"].as_i64().unwrap_or(0);
    let ts = res["timestamp"].as_array().ok_or_else(|| DataError::Parse("missing timestamps".into()))?;
    let adj = res["indicators"]["adjclose"][0]["adjclose"].as_array();
    let close = res["indicators"]["quote"][0]["close"].as_array();
    let prices = adj.or(close).ok_or_else(|| DataError::Parse("missing prices".into()))?;
    if prices.len() != ts.len() {
        return Err(DataError::Parse("timestamp/price length mismatch".into()));
    }
    let rows = ts
        .iter()
        .zip(prices.iter())
        .filter_map(|(t, p)| {
            let secs = t.as_i64()? + offset;
            let d = chrono::DateTime::from_timestamp(secs, 0)?.format("%Y-%m-%d").to_string();
            Some((d, p.as_f64()))
        })
        .collect();
    finish(ticker, "yahoo", rows)
}

/// Fallback loader: CSV with a `Date` column and an `Adj Close` (or `Close`) column.
pub fn load_csv(path: &Path, ticker: &str) -> Result<Series, DataError> {
    let mut rdr = csv::Reader::from_path(path).map_err(|e| DataError::Csv(e.to_string()))?;
    let headers = rdr.headers().map_err(|e| DataError::Csv(e.to_string()))?.clone();
    let find = |names: &[&str]| headers.iter().position(|h| names.iter().any(|n| h.eq_ignore_ascii_case(n)));
    let di = find(&["Date"]).ok_or_else(|| DataError::Csv("no 'Date' column".into()))?;
    let pi = find(&["Adj Close", "Adj_Close", "AdjClose", "Close"])
        .ok_or_else(|| DataError::Csv("no 'Adj Close' or 'Close' column".into()))?;
    let mut rows = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| DataError::Csv(e.to_string()))?;
        let date = rec.get(di).unwrap_or("").chars().take(10).collect::<String>();
        rows.push((date, rec.get(pi).and_then(|s| s.trim().parse::<f64>().ok())));
    }
    finish(ticker.to_uppercase(), "csv", rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticker_validation() {
        assert_eq!(validate_ticker(" spy ").unwrap(), "SPY");
        assert!(validate_ticker("^NSEI").is_ok());
        assert!(validate_ticker("a/b").is_err());
        assert!(validate_ticker("").is_err());
    }

    #[test]
    fn cleaning_drops_bad_rows() {
        let rows = vec![
            ("2024-01-03".into(), Some(11.0)),
            ("2024-01-02".into(), Some(10.0)),
            ("2024-01-04".into(), None),
            ("2024-01-05".into(), Some(-1.0)),
            ("2024-01-02".into(), Some(10.0)),
        ];
        let (g, dropped) = clean(rows);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].0, "2024-01-02"); // sorted
        assert_eq!(dropped, 3);
    }
}
