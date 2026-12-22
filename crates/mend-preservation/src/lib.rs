#![forbid(unsafe_code)]
use mend_contract::ProtectedState;
pub fn score(states: &[ProtectedState]) -> f64 {
    if states.is_empty() {
        return 0.0;
    }
    states
        .iter()
        .filter(|s| s.checkpoint_hash == s.current_hash)
        .count() as f64
        / states.len() as f64
}
#[derive(Debug, Clone)]
pub struct ProtectionSet {
    states: Vec<ProtectedState>,
    sealed: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub enum ProtectionEvent {
    Sealed { count: usize },
    Violated { score: f64 },
}
pub trait ProtectionPort {
    fn observe(&self, id: &str) -> Result<String, String>;
}
impl ProtectionSet {
    pub fn seal(states: Vec<ProtectedState>) -> Result<(Self, ProtectionEvent), String> {
        if states.is_empty() {
            return Err("protected state set cannot be empty".into());
        }
        let s = score(&states);
        if s < 1.0 {
            return Err("checkpoint already differs from current protected state".into());
        }
        let n = states.len();
        Ok((
            Self {
                states,
                sealed: true,
            },
            ProtectionEvent::Sealed { count: n },
        ))
    }
    pub fn verify(&self) -> Result<(), ProtectionEvent> {
        let s = score(&self.states);
        if self.sealed && s >= 1.0 {
            Ok(())
        } else {
            Err(ProtectionEvent::Violated { score: s })
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutation_visible() {
        assert_eq!(
            score(&[ProtectedState {
                id: "x".into(),
                checkpoint_hash: "a".into(),
                current_hash: "b".into()
            }]),
            0.0
        )
    }
}
