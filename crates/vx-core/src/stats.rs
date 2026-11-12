//! Descriptive statistics.
//!
//! Variance / std use the sample (n-1) denominator. Skewness and kurtosis use
//! population moments (m3/m2^1.5, m4/m2^2), matching scipy's default
//! (bias=True). Kurtosis is the raw (non-excess) value; a normal has 3.

use serde::Serialize;

pub fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

pub fn median(x: &[f64]) -> f64 {
    let mut v = x.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

/// Sample variance (n-1).
pub fn variance(x: &[f64]) -> f64 {
    let m = mean(x);
    x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (x.len() as f64 - 1.0)
}

pub fn std_dev(x: &[f64]) -> f64 {
    variance(x).sqrt()
}

fn central_moment(x: &[f64], k: i32) -> f64 {
    let m = mean(x);
    x.iter().map(|v| (v - m).powi(k)).sum::<f64>() / x.len() as f64
}

pub fn skewness(x: &[f64]) -> f64 {
    central_moment(x, 3) / central_moment(x, 2).powf(1.5)
}

/// Raw kurtosis (normal = 3).
pub fn kurtosis(x: &[f64]) -> f64 {
    central_moment(x, 4) / central_moment(x, 2).powi(2)
}

#[derive(Debug, Serialize)]
pub struct Summary {
    pub n: usize,
    pub mean: f64,
    pub median: f64,
    pub variance: f64,
    pub std_dev: f64,
    pub skewness: f64,
    pub kurtosis: f64,
    pub excess_kurtosis: f64,
    pub min: f64,
    pub max: f64,
}

/// Returns `None` if fewer than 4 observations (moments unreliable).
pub fn summarize(x: &[f64]) -> Option<Summary> {
    if x.len() < 4 {
        return None;
    }
    let k = kurtosis(x);
    Some(Summary {
        n: x.len(),
        mean: mean(x),
        median: median(x),
        variance: variance(x),
        std_dev: std_dev(x),
        skewness: skewness(x),
        kurtosis: k,
        excess_kurtosis: k - 3.0,
        min: x.iter().cloned().fold(f64::INFINITY, f64::min),
        max: x.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_moments() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!((mean(&x) - 3.0).abs() < 1e-12);
        assert!((variance(&x) - 2.5).abs() < 1e-12); // sample variance
        assert!((median(&x) - 3.0).abs() < 1e-12);
        assert!(skewness(&x).abs() < 1e-12); // symmetric
        // population m4/m2^2 = 6.8/4 = 1.7
        assert!((kurtosis(&x) - 1.7).abs() < 1e-12);
    }

    #[test]
    fn summarize_needs_data() {
        assert!(summarize(&[1.0, 2.0]).is_none());
    }
}
