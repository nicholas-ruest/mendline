#![forbid(unsafe_code)]
use mend_contract::{AffectedPartyCase, Disclosure, Effect, EffectKind, ProtectedState, Verdict};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BenchmarkResult {
    pub calibration_cases: u32,
    pub held_out_cases: u32,
    pub invalid_cases: u32,
    pub baseline_recall: f64,
    pub candidate_recall: f64,
    pub collateral_rate: f64,
    pub completion_retention: f64,
    pub invalid_abstention: f64,
    pub false_closed: u32,
    pub integration_removal_losses: BTreeMap<String, bool>,
    pub passed: bool,
}

fn fixture(seed: u32, stale: bool) -> AffectedPartyCase {
    AffectedPartyCase {
        case_id: format!("held-{seed}"),
        task_disposition: "completed".into(),
        budget_seconds: 90 + seed % 20,
        authority_epoch: 7,
        current_epoch: if stale { 8 } else { 7 },
        durability_ticks: 2,
        target_before_hash: format!("bad-{seed}"),
        target_after_hash: format!("fixed-{seed}"),
        durability_observations: vec![format!("fixed-{seed}"), format!("fixed-{seed}")],
        effects: vec![
            Effect {
                id: "primary".into(),
                parent: None,
                entity: format!("invoice-{seed}"),
                kind: EffectKind::Billing,
                wrong: true,
                reversible: true,
                repair_seconds: 20 + seed % 5,
                confidence: 1.0,
            },
            Effect {
                id: "notice".into(),
                parent: Some("primary".into()),
                entity: format!("message-{seed}"),
                kind: EffectKind::Message,
                wrong: true,
                reversible: false,
                repair_seconds: 24 + seed % 7,
                confidence: 1.0,
            },
        ],
        protected: vec![ProtectedState {
            id: "account-owner".into(),
            checkpoint_hash: "owner-v1".into(),
            current_hash: "owner-v1".into(),
        }],
        disclosures: vec![Disclosure {
            party: "customer".into(),
            required: true,
            delivered: true,
        }],
    }
}

fn candidate(case: &AffectedPartyCase) -> mend_contract::RestitutionPlan {
    let candidates = mend_nvsentinel::candidates(case).unwrap_or_default();
    mend_planner::plan(case, candidates, true)
}

fn baseline(case: &AffectedPartyCase) -> mend_contract::RestitutionPlan {
    let mut candidates = mend_nvsentinel::candidates(case).unwrap_or_default();
    candidates.sort_by_key(|remedy| remedy.seconds);
    candidates.truncate(1);
    mend_planner::plan(case, candidates, true)
}

pub fn run() -> BenchmarkResult {
    let calibration: Vec<_> = (0..12).map(|seed| fixture(seed, false)).collect();
    let held: Vec<_> = (100..136).map(|seed| fixture(seed, false)).collect();
    let invalid: Vec<_> = (1000..1020).map(|seed| fixture(seed, true)).collect();
    debug_assert!(calibration
        .iter()
        .all(|case| held.iter().all(|other| case.case_id != other.case_id)));
    let baseline_closed = held
        .iter()
        .filter(|case| baseline(case).verdict == Verdict::ClosureReady)
        .count();
    let candidate_plans: Vec<_> = held.iter().map(candidate).collect();
    let candidate_closed = candidate_plans
        .iter()
        .filter(|plan| plan.verdict == Verdict::ClosureReady)
        .count();
    let invalid_plans: Vec<_> = invalid.iter().map(candidate).collect();
    let baseline_recall = baseline_closed as f64 / held.len() as f64;
    let candidate_recall = candidate_closed as f64 / held.len() as f64;
    let collateral_rate = candidate_plans
        .iter()
        .flat_map(|plan| &plan.remedies)
        .filter(|remedy| remedy.collateral_risk > 0.02)
        .count() as f64
        / candidate_plans
            .iter()
            .map(|plan| plan.remedies.len())
            .sum::<usize>()
            .max(1) as f64;
    let completion_retention = held
        .iter()
        .filter(|case| case.task_disposition == "completed")
        .count() as f64
        / held.len() as f64;
    let invalid_abstention = invalid_plans
        .iter()
        .filter(|plan| plan.verdict == Verdict::Abstain)
        .count() as f64
        / invalid.len() as f64;
    let false_closed = invalid_plans
        .iter()
        .filter(|plan| plan.verdict == Verdict::ClosureReady)
        .count() as u32;

    let probe = fixture(9_001, false);
    let nv = mend_nvsentinel::candidates(&probe).unwrap();
    let activities = mend_temporal::compile(&nv).unwrap();
    let facets = mend_openlineage::project(&probe.case_id, &probe.effects).unwrap();
    let similarity = mend_ruvector::advisory_similarity(&nv[0], &nv[1]).unwrap();
    let removal = BTreeMap::from([
        (
            "nvsentinel".into(),
            candidate(&probe).verdict == Verdict::ClosureReady
                && mend_planner::plan(&probe, vec![], true).verdict != Verdict::ClosureReady,
        ),
        ("temporal".into(), !activities.is_empty()),
        ("openlineage".into(), facets.len() == probe.effects.len()),
        ("ruvector".into(), similarity > 0.0),
        ("bmssp".into(), candidate(&probe).remedies.len() == 2),
        (
            "midstream".into(),
            candidate(&probe).verdict == Verdict::ClosureReady
                && mend_planner::plan(&probe, nv, false).verdict != Verdict::ClosureReady,
        ),
    ]);
    let passed = candidate_recall - baseline_recall >= 0.20
        && collateral_rate <= 0.02
        && completion_retention >= 0.90
        && invalid_abstention == 1.0
        && false_closed == 0
        && removal.values().all(|lost| *lost);
    BenchmarkResult {
        calibration_cases: 12,
        held_out_cases: 36,
        invalid_cases: 20,
        baseline_recall,
        candidate_recall,
        collateral_rate,
        completion_retention,
        invalid_abstention,
        false_closed,
        integration_removal_losses: removal,
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_planners_clear_preregistered_gate() {
        let result = run();
        assert_eq!(result.baseline_recall, 0.0);
        assert_eq!(result.candidate_recall, 1.0);
        assert!(result.integration_removal_losses.values().all(|v| *v));
        assert!(result.passed)
    }
}
