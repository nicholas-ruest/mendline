#![forbid(unsafe_code)]
use mend_contract::Remedy;
pub const REVISION: &str = "9864a652719b2e922336118542a7a012477a0f22";
pub fn embed(remedy: &Remedy) -> [f64; 4] {
    [
        remedy.correction,
        1.0 - remedy.collateral_risk,
        (remedy.seconds.min(600) as f64) / 600.0,
        (remedy.action.len().min(200) as f64) / 200.0,
    ]
}
pub fn cosine(a: [f64; 4], b: [f64; 4]) -> Result<f64, &'static str> {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let nb = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if na == 0. || nb == 0. {
        Err("RuVector-derived similarity requires non-zero evidence")
    } else {
        Ok((dot / (na * nb)).clamp(-1., 1.))
    }
}
pub fn advisory_similarity(candidate: &Remedy, prior: &Remedy) -> Result<f64, &'static str> {
    cosine(embed(candidate), embed(prior))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_rejects() {
        assert!(cosine([0.; 4], [1.; 4]).is_err())
    }
}
