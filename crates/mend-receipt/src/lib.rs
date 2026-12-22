#![forbid(unsafe_code)]
use mend_contract::RestitutionPlan;
use sha2::{Digest, Sha256};
use std::fmt::Write;
pub fn digest(
    plan: &RestitutionPlan,
    integrations: &[String],
    findings: &[String],
) -> Result<String, String> {
    let mut canonical = format!(
        "{}|{:?}|{}|{:.6}|{:.6}|{:.6}|{:.6}|{:.6}|{:.6}|{:.6}|",
        plan.case_id,
        plan.verdict,
        plan.total_seconds,
        plan.residual_harm,
        plan.vector.correction,
        plan.vector.preservation,
        plan.vector.authority,
        plan.vector.task_disposition,
        plan.vector.disclosure,
        plan.vector.durability
    );
    for remedy in &plan.remedies {
        write!(
            canonical,
            "{}|{}|{}|{:?}|{}|{:.6}|{:.6}|{}|{}|",
            remedy.id,
            remedy.effect_id,
            remedy.action,
            remedy.kind,
            remedy.seconds,
            remedy.correction,
            remedy.collateral_risk,
            remedy.authority_epoch,
            remedy.source
        )
        .map_err(|error| error.to_string())?;
    }
    for value in plan.reasons.iter().chain(integrations).chain(findings) {
        write!(canonical, "{}:{}|", value.len(), value).map_err(|error| error.to_string())?;
    }
    Ok(format!("{:x}", Sha256::digest(canonical.as_bytes())))
}
#[derive(Debug, Clone)]
pub struct ClosureReceipt {
    digest: String,
    case_id: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptEvent {
    Issued { case_id: String, digest: String },
}
pub trait ReceiptRepository {
    fn append(&mut self, receipt: &ClosureReceipt) -> Result<(), String>;
}
impl ClosureReceipt {
    pub fn issue(
        plan: &RestitutionPlan,
        integrations: &[String],
        findings: &[String],
    ) -> Result<(Self, ReceiptEvent), String> {
        let d = digest(plan, integrations, findings)?;
        let event = ReceiptEvent::Issued {
            case_id: plan.case_id.clone(),
            digest: d.clone(),
        };
        Ok((
            Self {
                digest: d,
                case_id: plan.case_id.clone(),
            },
            event,
        ))
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn case_id(&self) -> &str {
        &self.case_id
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use mend_contract::{RecoveryVector, Verdict};
    #[test]
    fn deterministic() {
        let p = RestitutionPlan {
            case_id: "c".into(),
            remedies: vec![],
            vector: RecoveryVector {
                correction: 0.,
                preservation: 0.,
                authority: 0.,
                task_disposition: 0.,
                disclosure: 0.,
                durability: 0.,
            },
            residual_harm: 1.,
            total_seconds: 0,
            verdict: Verdict::Abstain,
            reasons: vec![],
        };
        assert_eq!(digest(&p, &[], &[]).unwrap(), digest(&p, &[], &[]).unwrap())
    }
}
