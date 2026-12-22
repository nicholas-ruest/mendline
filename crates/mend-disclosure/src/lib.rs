#![forbid(unsafe_code)]
use mend_contract::Disclosure;
pub fn score(items: &[Disclosure]) -> f64 {
    let required: Vec<_> = items.iter().filter(|d| d.required).collect();
    if required.is_empty() {
        1.0
    } else {
        required.iter().filter(|d| d.delivered).count() as f64 / required.len() as f64
    }
}
#[derive(Debug, Clone)]
pub struct DisclosurePack {
    items: Vec<Disclosure>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisclosureEvent {
    Delivered(String),
    Pending(Vec<String>),
}
pub trait DisclosurePort {
    fn deliver(&mut self, party: &str, body: &str) -> Result<(), String>;
}
impl DisclosurePack {
    pub fn new(items: Vec<Disclosure>) -> Self {
        Self { items }
    }
    pub fn record(&mut self, party: &str) -> Result<DisclosureEvent, String> {
        let d = self
            .items
            .iter_mut()
            .find(|d| d.party == party)
            .ok_or("unknown affected party")?;
        d.delivered = true;
        Ok(DisclosureEvent::Delivered(party.into()))
    }
    pub fn close(&self) -> Result<(), DisclosureEvent> {
        let pending: Vec<_> = self
            .items
            .iter()
            .filter(|d| d.required && !d.delivered)
            .map(|d| d.party.clone())
            .collect();
        if pending.is_empty() {
            Ok(())
        } else {
            Err(DisclosureEvent::Pending(pending))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_notice_blocks_then_closes_after_recording() {
        let mut pack = DisclosurePack::new(vec![Disclosure {
            party: "customer".into(),
            required: true,
            delivered: false,
        }]);
        assert_eq!(
            pack.close(),
            Err(DisclosureEvent::Pending(vec!["customer".into()]))
        );
        assert_eq!(
            pack.record("customer").unwrap(),
            DisclosureEvent::Delivered("customer".into())
        );
        assert_eq!(pack.close(), Ok(()));
    }

    #[test]
    fn unknown_party_cannot_be_fabricated() {
        let mut pack = DisclosurePack::new(vec![]);
        assert_eq!(
            pack.record("stranger"),
            Err("unknown affected party".into())
        );
    }
}
