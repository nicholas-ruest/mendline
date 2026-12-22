#![forbid(unsafe_code)]
use mend_contract::Effect;
use std::collections::BTreeSet;
pub const REVISION: &str = "e7640aec5049810e8595161dd590c88d57d1b810";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectFacet {
    pub run_id: String,
    pub parent_run: Option<String>,
    pub entity: String,
}
pub fn project(case_id: &str, effects: &[Effect]) -> Result<Vec<EffectFacet>, &'static str> {
    if case_id.trim().is_empty() {
        return Err("OpenLineage-derived run namespace required");
    }
    let ids: BTreeSet<_> = effects.iter().map(|e| e.id.as_str()).collect();
    if effects
        .iter()
        .any(|e| e.parent.as_deref().is_some_and(|p| !ids.contains(p)))
    {
        return Err("lineage facet contains a missing parent run");
    }
    Ok(effects
        .iter()
        .map(|e| EffectFacet {
            run_id: format!("{case_id}/{}", e.id),
            parent_run: e.parent.as_ref().map(|p| format!("{case_id}/{p}")),
            entity: e.entity.clone(),
        })
        .collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blank_namespace_rejects() {
        assert!(project("", &[]).is_err())
    }
}
