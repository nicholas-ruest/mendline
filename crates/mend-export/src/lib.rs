#![forbid(unsafe_code)]
use mend_contract::RestitutionPlan;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClosurePack {
    pub schema: String,
    pub plan: RestitutionPlan,
    pub integrations: Vec<String>,
    pub findings: Vec<String>,
    pub receipt: String,
}
pub fn pack(
    plan: &RestitutionPlan,
    integrations: &[String],
    findings: &[String],
) -> Result<String, String> {
    let receipt = mend_receipt::digest(plan, integrations, findings)?;
    serde_json::to_string_pretty(&ClosurePack {
        schema: "mendline.closure.v1".into(),
        plan: plan.clone(),
        integrations: integrations.to_vec(),
        findings: findings.to_vec(),
        receipt,
    })
    .map_err(|e| e.to_string())
}
pub fn restore(raw: &str) -> Result<ClosurePack, String> {
    let p: ClosurePack = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    if p.schema != "mendline.closure.v1" {
        return Err("unknown closure pack schema".into());
    }
    let expected = mend_receipt::digest(&p.plan, &p.integrations, &p.findings)?;
    if p.receipt != expected {
        return Err(format!(
            "closure pack receipt mismatch: stored={} expected={}",
            &p.receipt[..12],
            &expected[..12]
        ));
    }
    Ok(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrong_schema_rejects() {
        assert!(restore(r#"{"schema":"wrong"}"#).is_err())
    }
}
