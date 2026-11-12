# VolatilityX

Financial volatility and risk forecasting (ARCH / GARCH / EGARCH, VaR, Expected Shortfall) with a **Rust** backend and a **React + Plotly** frontend. Runs locally.

**Status:** Stage 2 of 14 (data pipeline, returns and descriptive statistics). Models, VaR/ES and backtesting are not implemented yet.

## Run

```
./run.sh        # builds the frontend, serves everything at http://127.0.0.1:8080
cargo test --workspace
```

Requires Rust (rustup) and Node.js. Data comes from Yahoo Finance's unofficial chart endpoint; if it fails, place `data/<TICKER>.csv` with columns `Date,Adj Close`.

## Layout

- `crates/vx-core` – returns and statistics (percent units)
- `crates/vx-data` – data loading and cleaning
- `crates/vx-api` – axum API on localhost
- `frontend/` – React + Vite + Plotly
