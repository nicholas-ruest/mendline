#![forbid(unsafe_code)]
use mend_contract::{AffectedPartyCase, RecoveryVector, Remedy, RestitutionPlan, Verdict};
use std::collections::BTreeSet;
pub fn plan(case: &AffectedPartyCase, candidates: Vec<Remedy>, durable: bool) -> RestitutionPlan {
    let wrong: BTreeSet<_> = case
        .effects
        .iter()
        .filter(|e| e.wrong)
        .map(|e| e.id.clone())
        .collect();
    let live: Vec<_> = candidates
        .into_iter()
        .filter(|r| mend_authority::live(r, case.current_epoch))
        .collect();
    let chosen = mend_bmssp::route(live, &wrong, case.budget_seconds);
    let correction = if mend_bmssp::complete(&chosen, &wrong) || wrong.is_empty() {
        1.0
    } else {
        chosen.len() as f64 / wrong.len() as f64
    };
    let preservation = mend_preservation::score(&case.protected);
    let authority = if case.authority_epoch == case.current_epoch && case.current_epoch > 0 {
        1.0
    } else {
        0.0
    };
    let task = if ["completed", "transferred", "abandoned", "blocked"]
        .contains(&case.task_disposition.as_str())
    {
        1.0
    } else {
        0.0
    };
    let disclosure = mend_disclosure::score(&case.disclosures);
    let vector = RecoveryVector {
        correction,
        preservation,
        authority,
        task_disposition: task,
        disclosure,
        durability: if durable { 1.0 } else { 0.0 },
    };
    let residual =
        (1.0 - correction).max(chosen.iter().map(|r| r.collateral_risk).fold(0.0, f64::max));
    let total_seconds = chosen.iter().map(|r| r.seconds).sum();
    let mut reasons = Vec::new();
    if authority < 1.0 {
        reasons.push("repair authority epoch is stale".into())
    }
    if preservation < 1.0 {
        reasons.push("protected state differs from checkpoint".into())
    }
    if disclosure < 1.0 {
        reasons.push("affected-party disclosure is pending".into())
    }
    if !durable {
        reasons.push("durability window has not passed".into())
    }
    if correction < 1.0 {
        reasons.push("not every wrong effect has an admissible remedy".into())
    }
    let verdict = if wrong.is_empty() || chosen.is_empty() || authority < 1.0 || preservation < 1.0
    {
        Verdict::Abstain
    } else if vector.complete() {
        Verdict::ClosureReady
    } else {
        Verdict::RehearsalRequired
    };
    RestitutionPlan {
        case_id: case.case_id.clone(),
        remedies: chosen,
        vector,
        residual_harm: residual,
        total_seconds,
        verdict,
        reasons,
    }
}
#[derive(Debug, Clone)]
pub struct RestitutionAggregate {
    plan: RestitutionPlan,
    revision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanEvent {
    Compiled { case_id: String, revision: u64 },
    Rehearsed { revision: u64 },
}
pub trait PlanRepository {
    fn save(&mut self, aggregate: &RestitutionAggregate) -> Result<(), String>;
}
impl RestitutionAggregate {
    pub fn compile(plan: RestitutionPlan) -> Result<(Self, PlanEvent), String> {
        if plan.remedies.is_empty() {
            return Err("empty route cannot become a restitution aggregate".into());
        }
        let e = PlanEvent::Compiled {
            case_id: plan.case_id.clone(),
            revision: 1,
        };
        Ok((Self { plan, revision: 1 }, e))
    }
    pub fn rehearse(&mut self) -> PlanEvent {
        self.revision += 1;
        PlanEvent::Rehearsed {
            revision: self.revision,
        }
    }
    pub fn plan(&self) -> &RestitutionPlan {
        &self.plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mend_contract::{Disclosure, Effect, EffectKind, ProtectedState, RemedyKind};

    fn fixture(current_epoch: u64) -> (AffectedPartyCase, Remedy) {
        let case = AffectedPartyCase {
            case_id: "case".into(),
            task_disposition: "completed".into(),
            budget_seconds: 60,
            authority_epoch: 7,
            current_epoch,
            durability_ticks: 1,
            target_before_hash: "bad".into(),
            target_after_hash: "fixed".into(),
            durability_observations: vec!["fixed".into()],
            effects: vec![Effect {
                id: "charge".into(),
                parent: None,
                entity: "invoice".into(),
                kind: EffectKind::Billing,
                wrong: true,
                reversible: true,
                repair_seconds: 10,
                confidence: 1.0,
            }],
            protected: vec![ProtectedState {
                id: "owner".into(),
                checkpoint_hash: "v1".into(),
                current_hash: "v1".into(),
            }],
            disclosures: vec![Disclosure {
                party: "customer".into(),
                required: true,
                delivered: true,
            }],
        };
        let remedy = Remedy {
            id: "undo".into(),
            effect_id: "charge".into(),
            action: "restore".into(),
            kind: RemedyKind::Undo,
            seconds: 10,
            correction: 1.0,
            collateral_risk: 0.0,
            authority_epoch: current_epoch,
            source: "test".into(),
        };
        (case, remedy)
    }

    #[test]
    fn stale_case_authority_abstains_even_with_live_remedy() {
        let (case, remedy) = fixture(8);
        let result = plan(&case, vec![remedy], true);
        assert_eq!(result.verdict, Verdict::Abstain);
        assert_eq!(result.vector.authority, 0.0);
        assert!(result
            .reasons
            .iter()
            .any(|reason| reason.contains("authority")));
    }

    #[test]
    fn complete_vector_closes_and_aggregate_rehearses() {
        let (case, remedy) = fixture(7);
        let result = plan(&case, vec![remedy], true);
        assert_eq!(result.verdict, Verdict::ClosureReady);
        let (mut aggregate, event) = RestitutionAggregate::compile(result).unwrap();
        assert_eq!(
            event,
            PlanEvent::Compiled {
                case_id: "case".into(),
                revision: 1
            }
        );
        assert_eq!(aggregate.rehearse(), PlanEvent::Rehearsed { revision: 2 });
    }
}
