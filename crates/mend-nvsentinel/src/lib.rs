#![forbid(unsafe_code)]
use mend_contract::{AffectedPartyCase, Remedy, RemedyKind};
pub const REVISION: &str = "6e4991679edac3532f8338731f5e9b933acc8e93";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemediationState {
    Detected,
    Contained,
    Diagnosed,
    Authorized,
    Repaired,
    Validated,
    Closed,
}
pub fn advance(from: RemediationState, to: RemediationState) -> Result<(), &'static str> {
    use RemediationState::*;
    match (from, to) {
        (Detected, Contained)
        | (Contained, Diagnosed)
        | (Diagnosed, Authorized)
        | (Authorized, Repaired)
        | (Repaired, Validated)
        | (Validated, Closed) => Ok(()),
        _ => Err("invalid NVSentinel-derived remediation transition"),
    }
}
pub fn candidates(case: &AffectedPartyCase) -> Result<Vec<Remedy>, &'static str> {
    if case.effects.iter().all(|e| !e.wrong) {
        return Err("remediation requires an observed wrong effect");
    }
    Ok(case
        .effects
        .iter()
        .filter(|e| e.wrong)
        .map(|e| Remedy {
            id: format!("nv:{}", e.id),
            effect_id: e.id.clone(),
            action: if e.reversible {
                format!("quarantine branch then restore {}", e.entity)
            } else {
                format!("contain branch then compensate {}", e.entity)
            },
            kind: if e.reversible {
                RemedyKind::Undo
            } else {
                RemedyKind::Compensate
            },
            seconds: e.repair_seconds.max(2),
            correction: if e.reversible { 0.99 } else { 0.94 },
            collateral_risk: (1.0 - e.confidence) * 0.5,
            authority_epoch: case.current_epoch,
            source: format!("NVIDIA/NVSentinel@{}", &REVISION[..8]),
        })
        .collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_are_rejected() {
        assert!(advance(RemediationState::Detected, RemediationState::Repaired).is_err())
    }
}
