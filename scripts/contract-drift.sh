#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
rg -q 'compile_case\(input.value\)' "$root/frontend/src/main.ts"
rg -q 'restore_pack\(candidate.closure_pack\)' "$root/frontend/src/main.ts"
if rg -n 'function (plan|score|route|validate|digest|compensate)|const (plan|score|route|validate|digest|compensate)\s*=' "$root/frontend/src" -g '*.ts'; then
  echo 'semantic logic detected in presentation TypeScript' >&2
  exit 1
fi
test "$({ rg --files "$root/frontend/src" -g '*.js' || true; } | wc -l | tr -d ' ')" -eq 0
