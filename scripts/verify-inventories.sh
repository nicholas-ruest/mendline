#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
test "$(jq -r .qualifying_production_count "$root/inventories/crates.json")" -ge 20
test "$(jq -r .count "$root/inventories/adrs.json")" -ge 25
test "$(jq -r .count "$root/inventories/contexts.json")" -ge 10
test "$(find "$root/docs/adrs" -name 'ADR-*.md' | wc -l | tr -d ' ')" -ge 25
for section in '## Context' '## Alternatives considered' '## Decision' '## Tradeoffs' '## Consequences' '## Validation evidence'; do
  test "$(rg -l "$section" "$root/docs/adrs" | wc -l | tr -d ' ')" -eq 25
done
for crate in $(jq -r '.production[]' "$root/inventories/crates.json"); do
  test -s "$root/crates/$crate/src/lib.rs"
  rg -q 'pub (fn|struct|enum|trait|const)' "$root/crates/$crate/src/lib.rs"
done
test "$(rg -n '^## [0-9]+\.' "$root/docs/ddd-contexts.md" | wc -l | tr -d ' ')" -eq 10
