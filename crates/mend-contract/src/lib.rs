#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AffectedPartyCase {
    pub case_id: String,
    pub task_disposition: String,
    pub budget_seconds: u32,
    pub authority_epoch: u64,
    pub current_epoch: u64,
    pub durability_ticks: u32,
    pub target_before_hash: String,
    pub target_after_hash: String,
    pub durability_observations: Vec<String>,
    pub effects: Vec<Effect>,
    pub protected: Vec<ProtectedState>,
    pub disclosures: Vec<Disclosure>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub id: String,
    pub parent: Option<String>,
    pub entity: String,
    pub kind: EffectKind,
    pub wrong: bool,
    pub reversible: bool,
    pub repair_seconds: u32,
    pub confidence: f64,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    Account,
    Billing,
    Delivery,
    Message,
    Derived,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProtectedState {
    pub id: String,
    pub checkpoint_hash: String,
    pub current_hash: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Disclosure {
    pub party: String,
    pub required: bool,
    pub delivered: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Remedy {
    pub id: String,
    pub effect_id: String,
    pub action: String,
    pub kind: RemedyKind,
    pub seconds: u32,
    pub correction: f64,
    pub collateral_risk: f64,
    pub authority_epoch: u64,
    pub source: String,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RemedyKind {
    Undo,
    Compensate,
    ForwardRepair,
    Escalate,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecoveryVector {
    pub correction: f64,
    pub preservation: f64,
    pub authority: f64,
    pub task_disposition: f64,
    pub disclosure: f64,
    pub durability: f64,
}
impl RecoveryVector {
    pub fn complete(&self) -> bool {
        [
            self.correction,
            self.preservation,
            self.authority,
            self.task_disposition,
            self.disclosure,
            self.durability,
        ]
        .into_iter()
        .all(|v| v >= 0.999)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    ClosureReady,
    RehearsalRequired,
    Abstain,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RestitutionPlan {
    pub case_id: String,
    pub remedies: Vec<Remedy>,
    pub vector: RecoveryVector,
    pub residual_harm: f64,
    pub total_seconds: u32,
    pub verdict: Verdict,
    pub reasons: Vec<String>,
}
#[derive(Debug, Error, PartialEq)]
pub enum ContractError {
    #[error("case id is required")]
    MissingId,
    #[error("budget must be within 15..=1800 seconds")]
    InvalidBudget,
    #[error("durability ticks must be within 1..=48")]
    InvalidDurability,
    #[error("case requires at least one effect")]
    EmptyEffects,
    #[error("confidence must be within 0..=1")]
    InvalidConfidence,
}
impl AffectedPartyCase {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.case_id.trim().is_empty() {
            return Err(ContractError::MissingId);
        }
        if !(15..=1800).contains(&self.budget_seconds) {
            return Err(ContractError::InvalidBudget);
        }
        if !(1..=48).contains(&self.durability_ticks) {
            return Err(ContractError::InvalidDurability);
        }
        if self.target_before_hash.trim().is_empty()
            || self.target_after_hash.trim().is_empty()
            || self.target_before_hash == self.target_after_hash
            || self.durability_observations.len() != self.durability_ticks as usize
        {
            return Err(ContractError::InvalidDurability);
        }
        if self.effects.is_empty() {
            return Err(ContractError::EmptyEffects);
        }
        if self
            .effects
            .iter()
            .any(|e| !(0.0..=1.0).contains(&e.confidence))
        {
            return Err(ContractError::InvalidConfidence);
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_requires_every_obligation() {
        let mut v = RecoveryVector {
            correction: 1.,
            preservation: 1.,
            authority: 1.,
            task_disposition: 1.,
            disclosure: 1.,
            durability: 0.,
        };
        assert!(!v.complete());
        v.durability = 1.;
        assert!(v.complete());
    }
}
