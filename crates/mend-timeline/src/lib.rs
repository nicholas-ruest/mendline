#![forbid(unsafe_code)]
use mend_contract::{AffectedPartyCase, RestitutionPlan};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BraidNode {
    pub id: String,
    pub lane: String,
    pub label: String,
    pub order: u32,
    pub risk: f64,
}
pub fn braid(case: &AffectedPartyCase, plan: &RestitutionPlan) -> Vec<BraidNode> {
    let mut nodes = Vec::new();
    for (ei, e) in case.effects.iter().enumerate() {
        nodes.push(BraidNode {
            id: e.id.clone(),
            lane: "harm".into(),
            label: format!(
                "{} · {}",
                e.entity,
                if e.wrong {
                    "wrong effect"
                } else {
                    "observed effect"
                }
            ),
            order: ei as u32,
            risk: 1.0 - e.confidence,
        })
    }
    for (ri, r) in plan.remedies.iter().enumerate() {
        nodes.push(BraidNode {
            id: r.id.clone(),
            lane: "remedy".into(),
            label: r.action.clone(),
            order: ri as u32,
            risk: r.collateral_risk,
        })
    }
    nodes
}
#[derive(Debug, Clone)]
pub struct RemedyTimeline {
    nodes: Vec<BraidNode>,
}
pub trait TimelinePort {
    fn render(&self, nodes: &[BraidNode]) -> Result<(), String>;
}
impl RemedyTimeline {
    pub fn create(case: &AffectedPartyCase, plan: &RestitutionPlan) -> Result<Self, String> {
        let nodes = braid(case, plan);
        if nodes.is_empty() {
            Err("timeline requires observed or remedy nodes".into())
        } else {
            Ok(Self { nodes })
        }
    }
    pub fn nodes(&self) -> &[BraidNode] {
        &self.nodes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mend_contract::{
        Disclosure, Effect, EffectKind, ProtectedState, RecoveryVector, Remedy, RemedyKind, Verdict,
    };

    #[test]
    fn braid_keeps_harm_and_remedy_on_distinct_focusable_lanes() {
        let case = AffectedPartyCase {
            case_id: "case".into(),
            task_disposition: "completed".into(),
            budget_seconds: 30,
            authority_epoch: 1,
            current_epoch: 1,
            durability_ticks: 1,
            target_before_hash: "bad".into(),
            target_after_hash: "fixed".into(),
            durability_observations: vec!["fixed".into()],
            effects: vec![Effect {
                id: "effect".into(),
                parent: None,
                entity: "invoice".into(),
                kind: EffectKind::Billing,
                wrong: true,
                reversible: true,
                repair_seconds: 5,
                confidence: 0.8,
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
        let plan = RestitutionPlan {
            case_id: "case".into(),
            remedies: vec![Remedy {
                id: "remedy".into(),
                effect_id: "effect".into(),
                action: "restore invoice".into(),
                kind: RemedyKind::Undo,
                seconds: 5,
                correction: 1.0,
                collateral_risk: 0.1,
                authority_epoch: 1,
                source: "test".into(),
            }],
            vector: RecoveryVector {
                correction: 1.0,
                preservation: 1.0,
                authority: 1.0,
                task_disposition: 1.0,
                disclosure: 1.0,
                durability: 1.0,
            },
            residual_harm: 0.1,
            total_seconds: 5,
            verdict: Verdict::ClosureReady,
            reasons: vec![],
        };
        let timeline = RemedyTimeline::create(&case, &plan).unwrap();
        assert_eq!(timeline.nodes().len(), 2);
        assert_eq!(timeline.nodes()[0].lane, "harm");
        assert_eq!(timeline.nodes()[1].lane, "remedy");
        assert!(timeline.nodes()[0].label.contains("wrong effect"));
    }
}
