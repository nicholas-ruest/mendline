#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
count() { if [ -d "$2" ]; then rg --files "$2" -g "$1" | xargs wc -l | tail -1 | awk '{print $1}'; else echo 0; fi; }
rust_prod=$(rg --files "$root/crates" -g '*.rs' | rg -v '/tests?/|mend-benchmark|mend-cli' | xargs wc -l | tail -1 | awk '{print $1}')
rust_test=$(rg -n '#\[cfg\(test\)\]' "$root/crates" -g '*.rs' | wc -l | tr -d ' ')
ts_prod=$(count '*.ts' "$root/frontend/src")
js_runtime=$({ rg --files "$root/frontend/src" -g '*.js' || true; } | wc -l | tr -d ' ')
printf '{"rust_production_lines":%s,"rust_test_modules":%s,"typescript_presentation_and_test_lines":%s,"handwritten_runtime_javascript_files":%s}\n' "$rust_prod" "$rust_test" "$ts_prod" "$js_runtime"
