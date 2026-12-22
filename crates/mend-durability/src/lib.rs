#![forbid(unsafe_code)]
pub fn durable(expected: &str, observations: &[String], required: u32) -> bool {
    required > 0
        && observations.len() >= required as usize
        && observations.iter().all(|x| x == expected)
}
#[derive(Debug, Clone)]
pub struct DurabilityWindow {
    expected: String,
    required: u32,
    observed: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DurabilityEvent {
    Observed { tick: u32 },
    Passed,
    Failed,
}
pub trait ClockPort {
    fn next_tick(&mut self) -> Result<u64, String>;
}
impl DurabilityWindow {
    pub fn open(expected: &str, required: u32) -> Result<Self, String> {
        if expected.is_empty() || !(1..=48).contains(&required) {
            return Err("bounded expected state and 1..=48 ticks required".into());
        }
        Ok(Self {
            expected: expected.into(),
            required,
            observed: vec![],
        })
    }
    pub fn observe(&mut self, state: &str) -> DurabilityEvent {
        self.observed.push(state.into());
        DurabilityEvent::Observed {
            tick: self.observed.len() as u32,
        }
    }
    pub fn close(&self) -> DurabilityEvent {
        if durable(&self.expected, &self.observed, self.required) {
            DurabilityEvent::Passed
        } else {
            DurabilityEvent::Failed
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_rebreak_fails() {
        assert!(!durable("fixed", &["fixed".into(), "broken".into()], 2));
    }
}
