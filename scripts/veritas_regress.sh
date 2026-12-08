#!/usr/bin/env bash
# VERITAS prep regression: offline crate tests + sovereign pilot + optional live Meeting.
# Never sets production_clearance / live_market. Never touches Hub private memory.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STAMP="$(date +%Y%m%d-%H%M%S)"
OUT="${ROOT}/reports/veritas-regress-${STAMP}"
mkdir -p "$OUT"
export OUT
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
export PATH="${HOME}/.cargo/bin:/opt/homebrew/bin:/usr/bin:/bin:${PATH}"

{
  echo "VERITAS_REGRESS"
  echo "ts_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "tip=$(git -C "$ROOT" rev-parse --short HEAD)"
  echo "branch=$(git -C "$ROOT" rev-parse --abbrev-ref HEAD)"
  echo "native_vos=0"
  echo "production_clearance=false"
  echo "live_market=0"
  echo "private_memory_migrated=0"
} | tee "$OUT/header.txt"

echo "== persona-core ==" | tee "$OUT/persona.summary.txt"
cargo test -p persona-core --offline 2>&1 | tee "$OUT/persona-core.txt" >/dev/null
python3 - <<'PY' | tee -a "$OUT/persona.summary.txt"
import re
from pathlib import Path
import os
text = Path(os.environ["OUT"]).joinpath("persona-core.txt").read_text(errors="ignore")
n = sum(int(m.group(1)) for m in re.finditer(r"test result: ok\. (\d+) passed", text))
print(f"persona_core_passed_sum={n}")
PY

echo "== prisma-core ==" | tee "$OUT/prisma.summary.txt"
cargo test -p prisma-core --offline 2>&1 | tee "$OUT/prisma-core.txt" >/dev/null
python3 - <<'PY' | tee -a "$OUT/prisma.summary.txt"
import re
from pathlib import Path
import os
text = Path(os.environ["OUT"]).joinpath("prisma-core.txt").read_text(errors="ignore")
n = sum(int(m.group(1)) for m in re.finditer(r"test result: ok\. (\d+) passed", text))
print(f"prisma_core_passed_sum={n}")
PY

echo "== sovereign_pilot.sh ==" | tee "$OUT/pilot.summary.txt"
bash "$ROOT/scripts/sovereign_pilot.sh" 2>&1 | tee "$OUT/sovereign-pilot.txt" | tail -3 | tee -a "$OUT/pilot.summary.txt"

echo "== lumen-congress build ==" | tee "$OUT/congress.summary.txt"
cargo build --release -p lumen-congress --offline 2>&1 | tee "$OUT/lumen-congress-build.txt" | tail -3 | tee -a "$OUT/congress.summary.txt"

MEETING_BASE="${MEETING_BASE:-http://127.0.0.1:7888}"
if curl -fsS -m 2 "${MEETING_BASE}/health" >/dev/null 2>&1; then
  echo "== real_integration (live MeetingService) ==" | tee "$OUT/real.summary.txt"
  python3 "$ROOT/scripts/real_integration.py" 2>&1 | tee "$OUT/real-integration.txt" | tail -8 | tee -a "$OUT/real.summary.txt"
  if grep -q '^result=PASS$' "$OUT/real-integration.txt"; then
    echo "real_integration=PASS" | tee -a "$OUT/real.summary.txt"
  else
    echo "real_integration=FAIL" | tee -a "$OUT/real.summary.txt"
    echo "VERITAS_REGRESS_FAIL out=$OUT" | tee "$OUT/RESULT.txt"
    exit 1
  fi
else
  echo "real_integration=SKIP|meeting_down" | tee "$OUT/real.summary.txt"
fi

{
  echo "VERITAS_REGRESS_OK"
  echo "out=$OUT"
  echo "note=development_side_only_not_veritas_pass"
} | tee "$OUT/RESULT.txt"
echo "VERITAS_REGRESS_OK out=$OUT"
