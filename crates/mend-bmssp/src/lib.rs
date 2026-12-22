#![forbid(unsafe_code)]
use mend_contract::Remedy;
use std::collections::BTreeSet;
pub const REVISION: &str = "7008b461feae307dff1b240107f38a7ed8419f6c";
pub fn route(
    mut remedies: Vec<Remedy>,
    wrong_effects: &BTreeSet<String>,
    budget: u32,
) -> Vec<Remedy> {
    remedies.sort_by(|a, b| {
        let sa = (a.correction - a.collateral_risk) / a.seconds.max(1) as f64;
        let sb = (b.correction - b.collateral_risk) / b.seconds.max(1) as f64;
        sb.total_cmp(&sa).then_with(|| a.id.cmp(&b.id))
    });
    let mut chosen = Vec::new();
    let mut covered = BTreeSet::new();
    let mut spent = 0;
    for r in remedies {
        if covered.contains(&r.effect_id) || spent + r.seconds > budget {
            continue;
        }
        spent += r.seconds;
        covered.insert(r.effect_id.clone());
        chosen.push(r);
        if covered == *wrong_effects {
            break;
        }
    }
    chosen
}
pub fn complete(route: &[Remedy], wrong: &BTreeSet<String>) -> bool {
    wrong
        .iter()
        .all(|id| route.iter().any(|r| &r.effect_id == id))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_wrong_is_complete() {
        assert!(complete(&[], &BTreeSet::new()))
    }
}
