#![forbid(unsafe_code)]
use mend_contract::{AffectedPartyCase, RestitutionPlan};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MendlineResult {
    pub case: AffectedPartyCase,
    pub plan: RestitutionPlan,
    pub braid: Vec<mend_timeline::BraidNode>,
    pub integrations: Vec<String>,
    pub integration_ablations: BTreeMap<String, f64>,
    pub findings: Vec<String>,
    pub receipt: String,
    pub closure_pack: String,
    pub benchmark: mend_benchmark::BenchmarkResult,
}

fn integration_evidence(
    lifecycle_steps: usize,
    facets: usize,
    activity_keys: &[String],
    similarity: f64,
    route: usize,
    durable: bool,
) -> (Vec<String>, BTreeMap<String, f64>) {
    let integrations = vec![
        format!(
            "NVIDIA/NVSentinel 1.37.0@{} remediation-transitions={lifecycle_steps}",
            &mend_nvsentinel::REVISION[..8]
        ),
        format!(
            "Temporal 1.33.0@{} activity-keys={}",
            &mend_temporal::REVISION[..8],
            activity_keys.join(",")
        ),
        format!(
            "OpenLineage 1.56.0@{} effect-facets={facets}",
            &mend_openlineage::REVISION[..8]
        ),
        format!(
            "ruvnet/RuVector@{} advisory-similarity={similarity:.3}",
            &mend_ruvector::REVISION[..8]
        ),
        format!(
            "ruvnet/bmssp@{} route-nodes={route}",
            &mend_bmssp::REVISION[..8]
        ),
        format!(
            "ruvnet/Midstream@{} imported-delayed-durable={durable}",
            &mend_midstream::REVISION[..8]
        ),
    ];
    let ablations = BTreeMap::from([
        ("nvsentinel-remediation".into(), lifecycle_steps as f64),
        ("temporal-activities".into(), activity_keys.len() as f64),
        ("openlineage-facets".into(), facets as f64),
        ("ruvector-advisory".into(), similarity),
        ("bmssp-route".into(), route as f64),
        (
            "midstream-durability".into(),
            if durable { 1.0 } else { 0.0 },
        ),
    ]);
    (integrations, ablations)
}

pub fn compile(input: &str) -> Result<MendlineResult, String> {
    let parsed = mend_intake::parse_bounded(input)?;
    let (intake, _) = mend_intake::CaseIntake::accept(parsed)?;
    let case = intake.case().clone();
    let tree = mend_ancestry::EffectTree::rebuild(&case.effects, case.current_epoch)?;
    let facets = mend_openlineage::project(&case.case_id, &case.effects).map_err(str::to_string)?;
    if facets.len() != case.effects.len() {
        return Err("OpenLineage effect projection is incomplete".into());
    }

    use mend_nvsentinel::RemediationState as S;
    let lifecycle = [
        (S::Detected, S::Contained),
        (S::Contained, S::Diagnosed),
        (S::Diagnosed, S::Authorized),
        (S::Authorized, S::Repaired),
        (S::Repaired, S::Validated),
        (S::Validated, S::Closed),
    ];
    for &(from, to) in &lifecycle {
        mend_nvsentinel::advance(from, to).map_err(str::to_string)?;
    }
    let candidates = mend_nvsentinel::candidates(&case).map_err(str::to_string)?;
    let activities = mend_temporal::compile(&candidates).map_err(str::to_string)?;
    if activities.len() != candidates.len() {
        return Err("Temporal activity projection is incomplete".into());
    }
    let activity_keys: Vec<_> = activities
        .iter()
        .map(|activity| activity.idempotency_key.clone())
        .collect();

    let authority = mend_authority::RepairAuthority::establish(&case.case_id, case.current_epoch)?;
    for remedy in &candidates {
        authority
            .validate(remedy)
            .map_err(|event| format!("authority rejected remedy: {event:?}"))?;
    }
    let (protection, _) = mend_preservation::ProtectionSet::seal(case.protected.clone())?;
    protection
        .verify()
        .map_err(|event| format!("protected state failed: {event:?}"))?;
    let mut remedy_book = mend_compensation::RemedyBook::default();
    for remedy in mend_compensation::catalogue(&case)
        .into_iter()
        .chain(candidates.clone())
    {
        let _ = remedy_book.register(remedy);
    }
    let alternatives = remedy_book.ordered().len();

    let similarity = if candidates.len() > 1 {
        mend_ruvector::advisory_similarity(&candidates[0], &candidates[1])
            .map_err(str::to_string)?
    } else {
        0.0
    };
    let mut disclosure = mend_disclosure::DisclosurePack::new(case.disclosures.clone());
    for delivered in case.disclosures.iter().filter(|item| item.delivered) {
        let _ = disclosure.record(&delivered.party)?;
    }
    let disclosure_closed = disclosure.close().is_ok();

    let mut durability =
        mend_durability::DurabilityWindow::open(&case.target_after_hash, case.durability_ticks)?;
    for observation in &case.durability_observations {
        let _ = durability.observe(observation);
    }
    let window_passed = matches!(durability.close(), mend_durability::DurabilityEvent::Passed);
    let protected_hash = case
        .protected
        .iter()
        .map(|item| format!("{}={}", item.id, item.current_hash))
        .collect::<Vec<_>>()
        .join("|");
    let pre = mend_midstream::Snapshot {
        tick: 0,
        target_hash: case.target_before_hash.clone(),
        protected_hash: protected_hash.clone(),
    };
    let post = mend_midstream::Snapshot {
        tick: 1,
        target_hash: case.target_after_hash.clone(),
        protected_hash: protected_hash.clone(),
    };
    let delayed: Vec<_> = case
        .durability_observations
        .iter()
        .enumerate()
        .map(|(index, hash)| mend_midstream::Snapshot {
            tick: index as u32 + 2,
            target_hash: hash.clone(),
            protected_hash: protected_hash.clone(),
        })
        .collect();
    let timeline_passed = mend_midstream::compare(&pre, &post, &delayed).map_err(str::to_string)?;
    let durable = window_passed && timeline_passed;

    let plan = mend_planner::plan(&case, candidates, durable);
    if plan.remedies.is_empty() {
        return Err("no admissible restitution route; last accepted state is preserved".into());
    }
    let (mut aggregate, _) = mend_planner::RestitutionAggregate::compile(plan.clone())?;
    let _ = aggregate.rehearse();
    let timeline = mend_timeline::RemedyTimeline::create(&case, aggregate.plan())?;
    let braid = timeline.nodes().to_vec();
    let (integrations, ablations) = integration_evidence(
        lifecycle.len(),
        facets.len(),
        &activity_keys,
        similarity,
        plan.remedies.len(),
        durable,
    );
    let root_effect = case
        .effects
        .iter()
        .find(|effect| effect.wrong)
        .map(|effect| effect.id.as_str())
        .unwrap_or_default();
    let findings = vec![
        format!(
            "{} wrong effects routed; {} declared descendants",
            case.effects.iter().filter(|effect| effect.wrong).count(),
            tree.descendants(root_effect).len()
        ),
        format!(
            "{alternatives} catalogue alternatives; {} idempotent activities",
            activities.len()
        ),
        format!("{} protected states unchanged", case.protected.len()),
        format!("affected-party disclosure closed={disclosure_closed}"),
        format!("imported delayed observations passed={durable}"),
    ];
    let (closure_receipt, _) =
        mend_receipt::ClosureReceipt::issue(&plan, &integrations, &findings)?;
    let receipt = closure_receipt.digest().to_string();
    let closure_pack = mend_export::pack(&plan, &integrations, &findings)?;
    let benchmark = mend_benchmark::run();
    Ok(MendlineResult {
        case,
        plan,
        braid,
        integrations,
        integration_ablations: ablations,
        findings,
        receipt,
        closure_pack,
        benchmark,
    })
}

pub fn restore(raw: &str) -> Result<String, String> {
    let pack = mend_export::restore(raw)?;
    serde_json::to_string(&pack).map_err(|error| error.to_string())
}

pub fn demo_case() -> String {
    serde_json::json!({"case_id":"case-1042","task_disposition":"completed","budget_seconds":180,"authority_epoch":7,"current_epoch":7,"durability_ticks":3,"target_before_hash":"invoice-overcharged-v1","target_after_hash":"invoice-refunded-v2","durability_observations":["invoice-refunded-v2","invoice-refunded-v2","invoice-refunded-v2"],"effects":[{"id":"charge","parent":null,"entity":"invoice-88","kind":"billing","wrong":true,"reversible":true,"repair_seconds":34,"confidence":0.98},{"id":"email","parent":"charge","entity":"customer-email","kind":"message","wrong":true,"reversible":false,"repair_seconds":42,"confidence":0.93},{"id":"crm-note","parent":"email","entity":"crm-account-17","kind":"derived","wrong":false,"reversible":true,"repair_seconds":18,"confidence":0.96}],"protected":[{"id":"shipping-address","checkpoint_hash":"addr-v4","current_hash":"addr-v4"},{"id":"support-tier","checkpoint_hash":"tier-gold","current_hash":"tier-gold"}],"disclosures":[{"party":"customer","required":true,"delivered":false},{"party":"account-owner","required":false,"delivered":false}]}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_executes_all_integrations_but_requires_disclosure() {
        let result = compile(&demo_case()).unwrap();
        assert_eq!(result.integrations.len(), 6);
        assert_eq!(result.integration_ablations.len(), 6);
        assert_eq!(
            result.plan.verdict,
            mend_contract::Verdict::RehearsalRequired
        );
        assert!(result.benchmark.passed)
    }
    #[test]
    fn stale_case_abstains() {
        let mut value: serde_json::Value = serde_json::from_str(&demo_case()).unwrap();
        value["current_epoch"] = 999.into();
        let result = compile(&value.to_string()).unwrap();
        assert_eq!(result.plan.verdict, mend_contract::Verdict::Abstain)
    }
    #[test]
    fn closure_pack_round_trips_through_rust() {
        let result = compile(&demo_case()).unwrap();
        let restored = restore(&result.closure_pack).unwrap();
        assert!(restored.contains("mendline.closure.v1"));
        assert!(restored.contains(&result.receipt))
    }
    #[test]
    fn imported_rebreak_prevents_closure() {
        let mut value: serde_json::Value = serde_json::from_str(&demo_case()).unwrap();
        value["durability_observations"][2] = "invoice-overcharged-v1".into();
        let result = compile(&value.to_string()).unwrap();
        assert_eq!(result.plan.vector.durability, 0.0)
    }
}
