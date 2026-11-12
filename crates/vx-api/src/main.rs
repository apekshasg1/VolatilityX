//! VolatilityX API server. Binds to localhost only.
//!
//!   GET /api/health
//!   GET /api/data?ticker=SPY&years=10&window=21
//!
//! If `frontend/dist` exists it is served at `/` so one process runs everything.

use axum::{
    extract::Query,
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tower_http::{cors::CorsLayer, services::{ServeDir, ServeFile}};
use vx_core::{returns, stats};

#[derive(Deserialize)]
struct DataQuery {
    ticker: Option<String>,
    years: Option<u32>,
    window: Option<usize>,
}

#[derive(Serialize)]
struct DataResponse {
    ticker: String,
    source: String,
    /// "percent" – all return/vol fields
    units: &'static str,
    n_prices: usize,
    dropped_rows: usize,
    dates: Vec<String>,
    prices: Vec<f64>,
    /// Log returns in percent; element i belongs to dates[i+1].
    log_returns_pct: Vec<f64>,
    simple_returns_pct: Vec<f64>,
    rolling_window: usize,
    /// Rolling annualised vol (percent), aligned with log_returns_pct; null before first full window.
    rolling_ann_vol_pct: Vec<Option<f64>>,
    ann_vol_pct: f64,
    summary: Option<stats::Summary>,
    /// Present when Yahoo failed and a local CSV was used instead.
    warning: Option<String>,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

type ApiErr = (StatusCode, Json<ErrorBody>);

fn err(code: StatusCode, msg: impl Into<String>) -> ApiErr {
    (code, Json(ErrorBody { error: msg.into() }))
}

async fn health() -> &'static str {
    "ok"
}

async fn data(Query(q): Query<DataQuery>) -> Result<Json<DataResponse>, ApiErr> {
    let ticker = vx_data::validate_ticker(q.ticker.as_deref().unwrap_or("SPY"))
        .map_err(|e| err(StatusCode::BAD_REQUEST, e.to_string()))?;
    let years = q.years.unwrap_or(10);
    let window = q.window.unwrap_or(21).clamp(2, 252);

    let mut warning = None;
    let series = match vx_data::fetch_yahoo(&ticker, years).await {
        Ok(s) => s,
        Err(e) => {
            // Documented fallback: data/<TICKER>.csv (columns: Date, Adj Close)
            let safe = ticker.replace('^', "_");
            let path = PathBuf::from(format!("data/{safe}.csv"));
            if path.exists() {
                warning = Some(format!("Yahoo fetch failed ({e}); using local file {}", path.display()));
                vx_data::load_csv(&path, &ticker)
                    .map_err(|e| err(StatusCode::BAD_GATEWAY, e.to_string()))?
            } else {
                return Err(err(
                    StatusCode::BAD_GATEWAY,
                    format!(
                        "{e}. Fallback: place a CSV with columns 'Date,Adj Close' at {} and retry.",
                        path.display()
                    ),
                ));
            }
        }
    };

    let log_r = returns::log_returns(&series.prices);
    let simple_r = returns::simple_returns(&series.prices);
    let rolling = returns::rolling_ann_vol(&log_r, window);
    let ann = returns::annualise_vol(stats::std_dev(&log_r));
    Ok(Json(DataResponse {
        ticker: series.ticker,
        source: series.source,
        units: "percent",
        n_prices: series.prices.len(),
        dropped_rows: series.dropped,
        dates: series.dates,
        prices: series.prices,
        summary: stats::summarize(&log_r),
        log_returns_pct: log_r,
        simple_returns_pct: simple_r,
        rolling_window: window,
        rolling_ann_vol_pct: rolling,
        ann_vol_pct: ann,
        warning,
    }))
}

#[tokio::main]
async fn main() {
    let mut app = Router::new()
        .route("/api/health", get(health))
        .route("/api/data", get(data))
        .layer(CorsLayer::permissive());

    let dist = PathBuf::from("frontend/dist");
    if dist.join("index.html").exists() {
        let index = ServeFile::new(dist.join("index.html"));
        app = app.fallback_service(ServeDir::new(&dist).not_found_service(index));
        println!("Serving frontend from {}", dist.display());
    } else {
        println!("frontend/dist not found: run the Vite dev server (see README) or build the frontend.");
    }

    let addr = "127.0.0.1:8080";
    let listener = tokio::net::TcpListener::bind(addr).await.expect("cannot bind 127.0.0.1:8080 (port in use?)");
    println!("VolatilityX running at http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
