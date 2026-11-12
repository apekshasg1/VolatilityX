//! Return calculations. All outputs are in percent.

use crate::stats;

/// Trading days per year used for annualisation.
pub const TRADING_DAYS: f64 = 252.0;

/// Simple returns R_t = (P_t - P_{t-1}) / P_{t-1}, in percent. Length n-1.
pub fn simple_returns(prices: &[f64]) -> Vec<f64> {
    prices.windows(2).map(|w| 100.0 * (w[1] - w[0]) / w[0]).collect()
}

/// Log returns r_t = ln(P_t / P_{t-1}), in percent. Length n-1.
pub fn log_returns(prices: &[f64]) -> Vec<f64> {
    prices.windows(2).map(|w| 100.0 * (w[1] / w[0]).ln()).collect()
}

/// Annualise a daily standard deviation (NOT a variance): sigma * sqrt(252).
pub fn annualise_vol(daily_std: f64) -> f64 {
    daily_std * TRADING_DAYS.sqrt()
}

/// Rolling annualised volatility with a trailing window (uses only past and
/// current data). Entries before the first full window are `None`.
pub fn rolling_ann_vol(returns: &[f64], window: usize) -> Vec<Option<f64>> {
    (0..returns.len())
        .map(|i| {
            if window < 2 || i + 1 < window {
                None
            } else {
                Some(annualise_vol(stats::std_dev(&returns[i + 1 - window..=i])))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() < tol
    }

    #[test]
    fn simple_vs_log_100_90_100() {
        let p = [100.0, 90.0, 100.0];
        let s = simple_returns(&p);
        assert!(close(s[0], -10.0, 1e-12));
        assert!(close(s[1], 11.1111111, 1e-6));
        let l = log_returns(&p);
        assert!(close(l[0], -10.5360516, 1e-6));
        // Log returns are time-additive: total log return is 0.
        assert!(close(l[0] + l[1], 0.0, 1e-12));
    }

    #[test]
    fn log_return_small_move() {
        assert!(close(log_returns(&[100.0, 102.0])[0], 1.98026273, 1e-6));
    }

    #[test]
    fn annualisation_1pct_daily() {
        assert!(close(annualise_vol(1.0), 15.8745079, 1e-6));
    }

    #[test]
    fn rolling_vol_uses_only_past() {
        let r = [1.0, -1.0, 1.0, -1.0, 5.0];
        let v = rolling_ann_vol(&r, 4);
        assert!(v[..3].iter().all(|x| x.is_none()));
        // Value at index 3 must not depend on r[4].
        let v2 = rolling_ann_vol(&r[..4], 4);
        assert_eq!(v[3], v2[3]);
    }
}
