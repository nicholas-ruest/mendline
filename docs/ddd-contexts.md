# Mendline bounded contexts

## Context map

`Incident Intake → Effect Ancestry → Remedy Catalogue → Restitution Routing → Verification → Durability → Closure` is the main customer flow. Authority Epoch and Protected State are upstream conformist contexts that may veto a route. Disclosure supplies an independently required closure predicate. External adapters enter through anti-corruption layers; none may mutate an aggregate directly.

## 1. Incident Intake

- Boundary: bounded, schema-valid affected-party case input.
- Ubiquitous language: case, affected party, wrong effect, disposition.
- Aggregate: `CaseIntake` around `AffectedPartyCase`.
- Invariants: named case, 15–1,800 second budget, 1–48 durability ticks, at least one effect.
- Event: `Accepted`; repository port: `IntakeRepository`.
- ACL: JSON is parsed through `parse_bounded`; external fields are denied.
- Tests: oversized payload and invalid ranges reject without creating state.

## 2. Effect Ancestry

- Boundary: the declared causal descendants of observed external effects.
- Ubiquitous language: effect, parent, descendant, entity, effect epoch.
- Aggregate: `EffectTree`.
- Invariants: unique identities, no self-parent, no dangling parent, positive epoch.
- Event: rebuild; repository port: `AncestryPort`.
- ACL: OpenLineage facets are projected from internal effects, not accepted as domain objects.
- Tests: dangling ancestry rejects; deterministic descendant traversal.

## 3. Authority Epoch

- Boundary: whether a principal remains allowed to execute this remedy now.
- Ubiquitous language: principal, live epoch, stale authority, repair authority.
- Aggregate: `RepairAuthority`.
- Invariants: nonblank principal, positive epoch, remedy epoch equals live epoch.
- Events: `Validated`, `Rejected`; port: `AuthorityPort`.
- ACL: provider credentials never enter the case; adapters return only a current epoch.
- Tests: restored stale authority cannot close.

## 4. Protected State

- Boundary: named unrelated values that must remain unchanged while mending the target.
- Ubiquitous language: checkpoint hash, current hash, sealed protection set, violation.
- Aggregate: `ProtectionSet`.
- Invariants: nonempty set for closure; every named hash matches before and after repair.
- Events: `Sealed`, `Violated`; port: `ProtectionPort`.
- ACL: service-specific reads become content hashes outside the aggregate.
- Tests: one changed protected hash forces a zero preservation score.

## 5. Remedy Catalogue

- Boundary: admissible undo, compensation, forward-repair, and escalation actions.
- Ubiquitous language: remedy, undo, compensation, fixability, collateral risk.
- Aggregate: `RemedyBook`.
- Invariants: unique remedy identity; every remedy targets a declared wrong effect.
- Events: `Registered`, `Conflict`; port: `RemedyRepository`.
- ACL: NVSentinel-derived candidates are converted into internal `Remedy` values.
- Tests: duplicate identity conflicts and irreversible effects produce compensation.

## 6. Restitution Routing

- Boundary: the budget-feasible set of remedies proposed for one case.
- Ubiquitous language: route, uncovered wrong effect, restitution frontier, residual harm.
- Aggregate: `RestitutionAggregate`.
- Invariants: positive route, hard budget, one selected remedy per wrong effect, current authority.
- Events: `Compiled`, `Rehearsed`; port: `PlanRepository`.
- ACL: BMSSP-derived ordering is advisory until internal hard predicates pass.
- Tests: empty route rejects; a route is incomplete until all wrong effects are covered.

## 7. Verification

- Boundary: the six non-fungible recovery predicates.
- Ubiquitous language: correction, preservation, authority, disposition, disclosure, durability.
- Aggregate: `RecoveryVector` inside the plan.
- Invariants: closure requires all six values to equal one; no averaging or substitution.
- Event: verdict transition to rehearsal-required, abstain, or closure-ready.
- Port: authoritative state readers supplied by Authority, Protection, Disclosure, and Durability.
- ACL: adapter evidence is reduced to typed predicate inputs.
- Tests: one zero predicate prevents complete recovery.

## 8. Disclosure

- Boundary: notices owed to named affected parties.
- Ubiquitous language: affected party, required disclosure, delivered disclosure, pending notice.
- Aggregate: `DisclosurePack`.
- Invariants: every required notice is delivered before closure; optional parties do not lower the score.
- Events: `Delivered`, `Pending`; port: `DisclosurePort`.
- ACL: the app rehearses notice evidence but never sends a real message.
- Tests: a required undelivered notice gives disclosure score zero.

## 9. Durability

- Boundary: whether the accepted target and protected state persist over ordered observations.
- Ubiquitous language: pre snapshot, post snapshot, delayed tick, re-break.
- Aggregate: `DurabilityWindow`.
- Invariants: 1–48 ordered ticks, target equals the accepted post state, protected hashes stay unchanged.
- Events: `Observed`, `Passed`, `Failed`; port: `ClockPort`.
- ACL: Midstream snapshots become bounded hashes and ticks.
- Tests: a late re-break fails even after an initially successful repair.

## 10. Closure

- Boundary: the customer-readable, receipt-bound final disposition.
- Ubiquitous language: closure pack, receipt, findings, residual harm, non-claim.
- Aggregate: `ClosureReceipt` plus versioned `ClosurePack`.
- Invariants: known schema, deterministic SHA-256 receipt, all six integration contributions bound.
- Events: `Issued`; port: `ReceiptRepository`.
- ACL: restore revalidates the receipt in Rust before presentation.
- Tests: wrong schema or modified content rejects; repeated digest is deterministic.
