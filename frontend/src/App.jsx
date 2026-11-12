import { useEffect, useState } from "react";
import Plot from "./Plot.jsx";

const f = (v, d = 3) => (v == null ? "–" : v.toFixed(d));

function Stat({ label, value, hint }) {
  return (
    <div className="stat" title={hint}>
      <div className="stat-label">{label}</div>
      <div className="stat-value">{value}</div>
    </div>
  );
}

export default function App() {
  const [ticker, setTicker] = useState("SPY");
  const [years, setYears] = useState(10);
  const [window_, setWindow] = useState(21);
  const [d, setD] = useState(null);
  const [error, setError] = useState(null);
  const [loading, setLoading] = useState(false);

  async function load() {
    setLoading(true);
    setError(null);
    try {
      const r = await fetch(`/api/data?ticker=${encodeURIComponent(ticker)}&years=${years}&window=${window_}`);
      const body = await r.json();
      if (!r.ok) throw new Error(body.error || `HTTP ${r.status}`);
      setD(body);
    } catch (e) {
      setError(e.message);
      setD(null);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => { load(); /* initial load */ }, []);

  const s = d?.summary;
  const retDates = d ? d.dates.slice(1) : [];

  return (
    <div className="app">
      <header>
        <h1>VolatilityX</h1>
        <p className="sub">Financial volatility &amp; risk forecasting · Rust backend · all returns in percent</p>
      </header>

      <form className="controls" onSubmit={(e) => { e.preventDefault(); load(); }}>
        <label>Ticker <input value={ticker} onChange={(e) => setTicker(e.target.value)} /></label>
        <label>Years <input type="number" min="1" max="30" value={years} onChange={(e) => setYears(+e.target.value)} /></label>
        <label>Vol window (days) <input type="number" min="2" max="252" value={window_} onChange={(e) => setWindow(+e.target.value)} /></label>
        <button disabled={loading}>{loading ? "Loading…" : "Load"}</button>
        <span className="hint">Try SPY, QQQ, GLD, ^GSPC, ^NSEI</span>
      </form>

      {error && <div className="error">{error}</div>}
      {d?.warning && <div className="warn">{d.warning}</div>}

      {d && (
        <>
          <p className="meta">
            {d.ticker} · source: {d.source} · {d.n_prices} prices ({d.dates[0]} → {d.dates[d.dates.length - 1]}) · {d.dropped_rows} rows dropped in cleaning
          </p>

          <section className="stats">
            <Stat label="Annualised vol" value={`${f(d.ann_vol_pct, 2)}%`} hint="sqrt(252) × daily std of log returns" />
            <Stat label="Mean daily" value={`${f(s?.mean)}%`} />
            <Stat label="Daily std" value={`${f(s?.std_dev)}%`} />
            <Stat label="Skewness" value={f(s?.skewness)} hint="negative = heavier left tail" />
            <Stat label="Excess kurtosis" value={f(s?.excess_kurtosis)} hint="0 for a normal distribution" />
            <Stat label="Min / Max" value={`${f(s?.min, 2)}% / ${f(s?.max, 2)}%`} />
          </section>

          <section className="card">
            <Plot
              data={[{ x: d.dates, y: d.prices, type: "scatter", mode: "lines", name: "Adj close", line: { color: "#38bdf8", width: 1.5 } }]}
              layout={{ title: `${d.ticker} adjusted close`, xaxis: { title: "Date" }, yaxis: { title: "Price (currency units)" } }}
            />
            <p className="note">Prices are non-stationary levels. We never model them directly; all models use returns.</p>
          </section>

          <section className="card">
            <Plot
              data={[{ x: retDates, y: d.log_returns_pct, type: "scatter", mode: "lines", name: "Daily log return", line: { color: "#a78bfa", width: 1 } }]}
              layout={{ title: "Daily log returns", xaxis: { title: "Date" }, yaxis: { title: "Return (%)" } }}
            />
            <p className="note">Calm stretches and violent stretches alternate: this visual pattern is volatility clustering, tested formally in Stage 4.</p>
          </section>

          <section className="card">
            <Plot
              data={[{ x: retDates, y: d.rolling_ann_vol_pct, type: "scatter", mode: "lines", name: `${d.rolling_window}-day rolling vol`, line: { color: "#f59e0b", width: 1.5 } }]}
              layout={{ title: `Rolling annualised volatility (${d.rolling_window}-day window)`, xaxis: { title: "Date" }, yaxis: { title: "Annualised vol (%)" } }}
            />
            <p className="note">Backward-looking: each point uses only the trailing window ending that day. It is the benchmark the GARCH family must beat.</p>
          </section>
        </>
      )}
    </div>
  );
}
