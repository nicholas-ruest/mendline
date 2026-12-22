#![forbid(unsafe_code)]
use mend_contract::AffectedPartyCase;
pub fn parse_bounded(input: &str) -> Result<AffectedPartyCase, String> {
    if input.is_empty() || input.len() > 131_072 {
        return Err("case JSON must be within 1..=131072 bytes".into());
    }
    let case: AffectedPartyCase =
        serde_json::from_str(input).map_err(|e| format!("invalid case JSON: {e}"))?;
    case.validate().map_err(|e| e.to_string())?;
    Ok(case)
}
#[derive(Debug, Clone)]
pub struct CaseIntake {
    case: AffectedPartyCase,
    revision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntakeEvent {
    Accepted { case_id: String, revision: u64 },
}
pub trait IntakeRepository {
    fn store(&mut self, case: &CaseIntake) -> Result<(), String>;
}
impl CaseIntake {
    pub fn accept(case: AffectedPartyCase) -> Result<(Self, IntakeEvent), String> {
        case.validate().map_err(|e| e.to_string())?;
        let event = IntakeEvent::Accepted {
            case_id: case.case_id.clone(),
            revision: 1,
        };
        Ok((Self { case, revision: 1 }, event))
    }
    pub fn case(&self) -> &AffectedPartyCase {
        &self.case
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oversized_rejects() {
        assert!(parse_bounded(&"x".repeat(131_073)).is_err());
    }
}
