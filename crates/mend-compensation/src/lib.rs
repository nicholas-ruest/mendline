#![forbid(unsafe_code)]
use mend_contract::{AffectedPartyCase, Remedy, RemedyKind};
pub fn catalogue(case: &AffectedPartyCase) -> Vec<Remedy> {
    case.effects
        .iter()
        .filter(|e| e.wrong)
        .map(|e| {
            let (kind, action, correction) = if e.reversible {
                (
                    RemedyKind::Undo,
                    format!("restore {} from authoritative checkpoint", e.entity),
                    0.99,
                )
            } else {
                (
                    RemedyKind::Compensate,
                    format!("issue forward remedy for {}", e.entity),
                    0.92,
                )
            };
            Remedy {
                id: format!("remedy:{}", e.id),
                effect_id: e.id.clone(),
                action,
                kind,
                seconds: e.repair_seconds.max(1),
                correction,
                collateral_risk: 1.0 - e.confidence,
                authority_epoch: case.current_epoch,
                source: "case-catalogue".into(),
            }
        })
        .collect()
}
#[derive(Debug, Default)]
pub struct RemedyBook {
    items: std::collections::BTreeMap<String, Remedy>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemedyEvent {
    Registered(String),
    Conflict(String),
}
pub trait RemedyRepository {
    fn save(&mut self, book: &RemedyBook) -> Result<(), String>;
}
impl RemedyBook {
    pub fn register(&mut self, r: Remedy) -> Result<RemedyEvent, RemedyEvent> {
        if self.items.contains_key(&r.id) {
            return Err(RemedyEvent::Conflict(r.id));
        }
        let id = r.id.clone();
        self.items.insert(id.clone(), r);
        Ok(RemedyEvent::Registered(id))
    }
    pub fn ordered(&self) -> Vec<Remedy> {
        self.items.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mend_contract::{Disclosure, Effect, EffectKind, ProtectedState};

    fn case() -> AffectedPartyCase {
        AffectedPartyCase {
            case_id: "case".into(),
            task_disposition: "completed".into(),
            budget_seconds: 60,
            authority_epoch: 2,
            current_epoch: 2,
            durability_ticks: 1,
            target_before_hash: "bad".into(),
            target_after_hash: "fixed".into(),
            durability_observations: vec!["fixed".into()],
            effects: vec![Effect {
                id: "message".into(),
                parent: None,
                entity: "email".into(),
                kind: EffectKind::Message,
                wrong: true,
                reversible: false,
                repair_seconds: 8,
                confidence: 0.9,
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
        }
    }

    #[test]
    fn irreversible_effect_becomes_forward_compensation() {
        let remedies = catalogue(&case());
        assert_eq!(remedies.len(), 1);
        assert_eq!(remedies[0].kind, RemedyKind::Compensate);
        assert!(remedies[0].action.contains("forward remedy"));
    }

    #[test]
    fn book_rejects_duplicate_remedy_identity() {
        let remedy = catalogue(&case()).remove(0);
        let mut book = RemedyBook::default();
        assert!(book.register(remedy.clone()).is_ok());
        assert_eq!(
            book.register(remedy),
            Err(RemedyEvent::Conflict("remedy:message".into()))
        );
        assert_eq!(book.ordered().len(), 1);
    }
}
