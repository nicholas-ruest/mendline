#![forbid(unsafe_code)]
use mend_contract::Remedy;
use std::collections::BTreeSet;
pub const REVISION: &str = "27a8c6b8ba594e23f2664f08d59dc4c5255c8c5b";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub idempotency_key: String,
    pub remedy_id: String,
    pub attempt: u8,
}
pub fn compile(remedies: &[Remedy]) -> Result<Vec<Activity>, &'static str> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for r in remedies {
        let key = format!("mendline:{}:{}", r.effect_id, r.id);
        if !seen.insert(key.clone()) {
            return Err("duplicate Temporal-derived activity identity");
        }
        out.push(Activity {
            idempotency_key: key,
            remedy_id: r.id.clone(),
            attempt: 1,
        })
    }
    Ok(out)
}
pub fn can_compensate(activity: &Activity, confirmed_external_commit: bool) -> bool {
    confirmed_external_commit && activity.attempt == 1
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unconfirmed_effect_does_not_compensate() {
        let a = Activity {
            idempotency_key: "k".into(),
            remedy_id: "r".into(),
            attempt: 1,
        };
        assert!(!can_compensate(&a, false))
    }
}
