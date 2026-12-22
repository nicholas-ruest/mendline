#![forbid(unsafe_code)]
use mend_contract::Remedy;
pub fn live(remedy: &Remedy, current_epoch: u64) -> bool {
    remedy.authority_epoch == current_epoch && current_epoch > 0
}
#[derive(Debug, Clone)]
pub struct RepairAuthority {
    epoch: u64,
    principal: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityEvent {
    Validated { epoch: u64 },
    Rejected { expected: u64, actual: u64 },
}
pub trait AuthorityPort {
    fn current_epoch(&self, principal: &str) -> Result<u64, String>;
}
impl RepairAuthority {
    pub fn establish(principal: &str, epoch: u64) -> Result<Self, String> {
        if principal.trim().is_empty() || epoch == 0 {
            return Err("principal and positive epoch required".into());
        }
        Ok(Self {
            epoch,
            principal: principal.into(),
        })
    }
    pub fn validate(&self, remedy: &Remedy) -> Result<AuthorityEvent, AuthorityEvent> {
        if live(remedy, self.epoch) {
            Ok(AuthorityEvent::Validated { epoch: self.epoch })
        } else {
            Err(AuthorityEvent::Rejected {
                expected: self.epoch,
                actual: remedy.authority_epoch,
            })
        }
    }
    pub fn principal(&self) -> &str {
        &self.principal
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use mend_contract::RemedyKind;
    #[test]
    fn stale_rejects() {
        let r = Remedy {
            id: "r".into(),
            effect_id: "e".into(),
            action: "undo".into(),
            kind: RemedyKind::Undo,
            seconds: 2,
            correction: 1.,
            collateral_risk: 0.,
            authority_epoch: 1,
            source: "x".into(),
        };
        assert!(!live(&r, 2));
    }
}
