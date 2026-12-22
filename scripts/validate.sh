#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --release --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
cargo package --workspace --allow-dirty --list >/dev/null
if rg -n 'unsafe\s*\{' crates -g '*.rs'; then echo 'unsafe block found' >&2; exit 1; fi
cargo audit
npm ci --prefix frontend
wasm-pack build crates/mend-wasm --target web --out-dir ../../frontend/pkg --release
npm run test --prefix frontend
npm run typecheck --prefix frontend
(cd frontend && npm run lint)
npm run build --prefix frontend
npm audit --prefix frontend --omit=dev
./scripts/contract-drift.sh
./scripts/verify-inventories.sh
for svg in docs/assets/*.svg; do xmllint --noout "$svg"; rg -q '<animate' "$svg"; rg -q '<title' "$svg"; rg -q '<desc' "$svg"; done
test "$(find docs/assets -name '*.svg' | wc -l | tr -d ' ')" -ge 4
test "$(rg -n '^license\.workspace = true' crates/*/Cargo.toml | wc -l | tr -d ' ')" -eq 22
test "$(rg -n '^# ADR-' docs/adrs | wc -l | tr -d ' ')" -eq 25
cargo run --quiet -p mend-cli > evidence/demo-result.json
jq '.benchmark' evidence/demo-result.json > evidence/benchmark-result.json
jq -e '.benchmark.passed == true and (.integrations|length)==6 and (.integration_ablations|length)==6' evidence/demo-result.json >/dev/null
./scripts/language-inventory.sh > evidence/language-inventory.json
(cd frontend && npm run e2e)
git diff --check
