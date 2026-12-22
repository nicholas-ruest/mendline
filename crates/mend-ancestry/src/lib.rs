#![forbid(unsafe_code)]
use mend_contract::Effect;
use std::collections::{BTreeMap, BTreeSet};
pub fn build(effects: &[Effect]) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let ids: BTreeSet<_> = effects.iter().map(|e| e.id.clone()).collect();
    if ids.len() != effects.len() {
        return Err("duplicate effect identity".into());
    }
    let mut graph: BTreeMap<String, BTreeSet<String>> =
        ids.iter().map(|i| (i.clone(), BTreeSet::new())).collect();
    for e in effects {
        if let Some(parent) = &e.parent {
            if !ids.contains(parent) || parent == &e.id {
                return Err("dangling or self effect ancestry".into());
            }
            graph
                .get_mut(parent)
                .expect("known parent")
                .insert(e.id.clone());
        }
    }
    Ok(graph)
}
pub fn descendants(graph: &BTreeMap<String, BTreeSet<String>>, root: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut queue = vec![root.to_string()];
    while let Some(node) = queue.pop() {
        if let Some(children) = graph.get(&node) {
            for child in children {
                if out.insert(child.clone()) {
                    queue.push(child.clone())
                }
            }
        }
    }
    out
}
#[derive(Debug)]
pub struct EffectTree {
    graph: BTreeMap<String, BTreeSet<String>>,
    epoch: u64,
}
pub trait AncestryPort {
    fn persist(&mut self, tree: &EffectTree) -> Result<(), String>;
}
impl EffectTree {
    pub fn rebuild(effects: &[Effect], epoch: u64) -> Result<Self, String> {
        if epoch == 0 {
            return Err("ancestry epoch must be positive".into());
        }
        Ok(Self {
            graph: build(effects)?,
            epoch,
        })
    }
    pub fn descendants(&self, id: &str) -> BTreeSet<String> {
        descendants(&self.graph, id)
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use mend_contract::EffectKind;
    #[test]
    fn dangling_rejects() {
        let e = Effect {
            id: "e".into(),
            parent: Some("missing".into()),
            entity: "x".into(),
            kind: EffectKind::Account,
            wrong: true,
            reversible: true,
            repair_seconds: 2,
            confidence: 1.,
        };
        assert!(build(&[e]).is_err())
    }
}
