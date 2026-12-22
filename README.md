# 〽️ Mendline

**A local-first customer remedy studio for the moment an AI agent changes the real world incorrectly.** A support lead loads a bounded affected-party case, sees harmful effects braid into admissible remedies, verifies six non-fungible recovery obligations, and exports a receipt-bound closure pack without uploading customer data.

Mendline exists because a corrected field is not complete recovery. The original task may still be stranded, unrelated customer state may have changed, authority may have expired, the affected person may not know, or a later action may undo the fix.

![Mendline desktop customer-remedy flow](docs/assets/desktop.png)

## Enterprise-company integrations

| Official project | Maintainer | License | Pinned release / exact revision | Concrete role and execution location | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|---|
| [NVIDIA/NVSentinel](https://github.com/NVIDIA/NVSentinel) | NVIDIA | Apache-2.0 | 1.37.0 / `6e4991679edac3532f8338731f5e9b933acc8e93` | Authorization-aware containment/remediation lifecycle and candidate projection in `crates/mend-nvsentinel/src/lib.rs`; called by `mend-app::compile` | ordered transition and wrong-effect candidates / skipped transitions and no wrong effect reject | no explicit contain→diagnose→authorize→repair→validate lifecycle |
| [temporalio/temporal](https://github.com/temporalio/temporal) | Temporal Technologies | MIT | 1.33.0 / `27a8c6b8ba594e23f2664f08d59dc4c5255c8c5b` | stable activity/idempotency and confirmed-compensation boundary in `crates/mend-temporal/src/lib.rs`; executed before selection | unique effect-remedy activities / duplicate identity and unconfirmed compensation reject | remedy dispatch can no longer prove stable exactly-once intent |
| [OpenLineage/OpenLineage](https://github.com/OpenLineage/OpenLineage) | LF AI & Data | Apache-2.0 | 1.56.0 / `e7640aec5049810e8595161dd590c88d57d1b810` | case-scoped effect and parent-run facets in `crates/mend-openlineage/src/lib.rs`; every compiled case projects facets | valid scoped ancestry / blank namespace and missing parent reject | descendant effects lose stable causal run identities |

## Official Ruvnet integrations

| Official project | Maintainer | License | Pinned revision | Concrete role and execution location | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|---|
| [ruvnet/RuVector](https://github.com/ruvnet/ruvector) | Ruvnet | MIT | `9864a652719b2e922336118542a7a012477a0f22` | bounded four-component advisory similarity in `crates/mend-ruvector/src/lib.rs`; contribution is receipt-bound but never authorizes | finite candidate/prior cosine / zero evidence rejects | no visible similarity signal for prior remedy investigation |
| [ruvnet/bmssp](https://github.com/ruvnet/bmssp) | Ruvnet | MIT | `7008b461feae307dff1b240107f38a7ed8419f6c` | deterministic budgeted multi-source remedy routing in `crates/mend-bmssp/src/lib.rs`; indispensable to `mend-planner` | covers each wrong effect within budget / incomplete route stays non-closed | no budget-feasible restitution route or complete-correction predicate |
| [ruvnet/Midstream](https://github.com/ruvnet/midstream) | Ruvnet | Apache-2.0 | `0934fd3b2f92b4abf93d0d56e6d9085a8d4ad92e` | ordered pre/post/delayed snapshot comparison in `crates/mend-midstream/src/lib.rs`; indispensable to durability | stable target and protected hashes / missing, unordered, or re-broken snapshot rejects | closure cannot prove the repair persisted after the immediate response |

These are bounded, source-derived semantics, not embedded native upstream services and not a claim of upstream runtime equivalence. Exact adapters, success/rejection paths, and receipt-bound ablations are tested.

## What the customer does

1. Load or paste an affected-party case containing observed effects, protected-state hashes, current authority epoch, task disposition, and disclosures.
2. Compile an admissible restitution route locally in Rust/WASM.
3. Inspect the animated harm-to-remedy braid and the six independent closure predicates.
4. Export a deterministic JSON closure pack. On reload, Rust recomputes and verifies its receipt before presentation.

Invalid, hostile, over-budget, dangling, or stale-evidence input never replaces the last accepted result.

![Mendline mobile customer-remedy flow](docs/assets/mobile.png)

## Mechanism

Mendline implements a **typed restitution frontier** inspired by the 2026-12-16 Boundary separation of capability, authority, delegation, and recovery status, and made user-visible through NVIDIA NVSentinel 1.37.0's 2026-12-21 authorization-aware remediation lifecycle. It builds an effect DAG, rejects stale-authority edges, ranks one bounded remedy per wrong effect under a hard time budget, and closes only when correction, preservation, authority, task disposition, disclosure, and delayed durability are all satisfied.

Objective: minimize residual harm, collateral mutation, remedy time, and disclosure delay under six hard predicates. Graph projection is `O(V+E)` and the bounded selection is `O(C log C)` for `C` candidates. A general nondominated frontier can be exponential; Mendline caps input to 128 KiB, bounds durability to 48 ticks, selects at most one remedy per wrong effect, and abstains when evidence or budget is insufficient.

![Mendline workflow](docs/assets/workflow.svg)

![Typed restitution frontier](docs/assets/frontier.svg)

![Harm-to-remedy braid](docs/assets/braid.svg)

![Closure receipt binding](docs/assets/receipt.svg)

## Held-out ablation

The preregistered authored mechanism suite uses 12 calibration cases, 36 disjoint held-out cases, and 20 stale-authority cases. Both baseline and candidate execute the real planner: the cheapest-single-remedy baseline completed 0% of two-effect cases, while the candidate completed 100%, a **+100 point** gain over the required +20 points. Collateral mutation was 0%, retained task completion 100%, stale-authority abstention 100%, false-closed cases 0, and splits had no overlap. Six executed removal checks each lost its named capability and are reported with the benchmark.

These small authored fixtures prove deterministic mechanism behavior only. They are not evidence of a production recovery rate, customer acceptance, legal sufficiency, or real-service safety.

## Architecture

```mermaid
flowchart LR
  I[Incident Intake] --> A[Effect Ancestry]
  A --> C[Remedy Catalogue]
  C --> R[Restitution Routing]
  AU[Authority Epoch] --> R
  P[Protected State] --> V[Six-predicate Verification]
  R --> V
  D[Disclosure] --> V
  V --> T[Durability Window]
  T --> X[Closure Receipt + Pack]
```

The workspace contains 22 Rust crates; 20 own executed production responsibilities. Ten implemented DDD bounded contexts define aggregates, invariants, events, repository/port contracts, anti-corruption boundaries, and tests. See [the context map](docs/ddd-contexts.md) and machine-checkable [crate](inventories/crates.json), [context](inventories/contexts.json), and [ADR](inventories/adrs.json) inventories. Twenty-five accepted ADRs trace consequential decisions to code and validation.

## Outcome traceability

| User outcome | Contexts | Key crates | Evidence |
|---|---|---|---|
| See what the bad action changed | Incident Intake, Effect Ancestry | `mend-intake`, `mend-ancestry`, `mend-openlineage`, `mend-timeline` | dangling ancestry rejection; braid E2E |
| Choose an authorized bounded remedy | Authority Epoch, Remedy Catalogue, Routing | `mend-authority`, `mend-compensation`, `mend-nvsentinel`, `mend-temporal`, `mend-bmssp`, `mend-planner` | stale epoch and route coverage tests |
| Preserve customer state and disclosure | Protected State, Disclosure, Verification | `mend-preservation`, `mend-disclosure`, `mend-contract` | non-fungible vector tests; adversarial E2E |
| Prove the fix persisted and export it | Durability, Closure | `mend-midstream`, `mend-durability`, `mend-receipt`, `mend-export`, `mend-wasm` | re-break rejection; restart/restore E2E |

## Run and verify

Prerequisites: Rust 1.85.0, Node 22+, npm 10+, wasm-pack 0.15.1, `cargo-audit`, `xmllint`, and Playwright Chromium.

```bash
./scripts/validate.sh
```

For local development:

```bash
wasm-pack build crates/mend-wasm --target web --out-dir ../../frontend/pkg --release
npm ci --prefix frontend
npm run dev --prefix frontend
```

The fixed validation command runs format, warning-denied all-target/all-feature Clippy, all-feature tests, release/docs/package checks, unsafe and RustSec scans, fresh WASM, frozen frontend install, four component tests, strict typecheck/lint/build, production dependency audit, contract/inventory/XML/license/language gates, benchmark output, and desktop/mobile browser journeys.

## Language inventory

`scripts/language-inventory.sh` reports reproducible counts excluding generated, vendored, fixtures, docs, and build output: 1,719 Rust production lines, 20 Rust test modules, 107 TypeScript presentation/test lines, and zero handwritten runtime JavaScript files. Rust is 94.14% of handwritten functional Rust plus TypeScript lines and owns domain models, validation, algorithms, state machines, adapters, orchestration, receipts, export, and benchmark semantics. TypeScript is presentation, accessibility, interaction, persistence, and thin WASM transport only.

## Privacy and security

- Case data is processed locally and persisted only in browser localStorage after Rust accepts it.
- Input is capped at 128 KiB, unknown fields and invalid ranges reject, ancestry identities are checked, and no remote URI is fetched.
- Current authority is re-evaluated; a restored checkpoint cannot revive an old epoch.
- A closure pack is tamper-evident through SHA-256, not authenticated or encrypted.
- localStorage is not appropriate for secrets or regulated raw records; use pseudonymous identifiers and clear site data after use.
- The public demo never executes a real remedy or sends a disclosure.

## Limits and non-claims

Mendline cannot discover unreported effects, prove an external action is reversible, guarantee compensation is fair, establish that every protected field was declared, or observe effects after its chosen durability window. It is not a ticketing system, workflow engine, legal record, authority service, autonomous repair agent, or proof of real-world safety. BMSSP, RuVector, Midstream, NVSentinel, Temporal, and OpenLineage adapters are bounded source-derived semantics rather than embedded upstream runtimes.

## License

Mendline first-party source and assets are MIT licensed. Third-party projects retain their own licenses as disclosed above.
