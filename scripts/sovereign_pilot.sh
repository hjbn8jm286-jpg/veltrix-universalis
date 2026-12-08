#!/usr/bin/env bash
# Isolated non-production SOVEREIGN pilot via host CLI.
# Does not touch Hub private memory. TEST_ONLY KDF for local evidence only.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${ROOT}/reports/sovereign-pilot-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT"
BIN="${ROOT}/target/debug/prisma"
PASS='sovereign-pilot-only'
export PASS

cargo build -p prisma-cli --offline -q
"$BIN" stage | tee "$OUT/stage.txt"
"$BIN" create --out "$OUT/Project.prsm" --password "$PASS" --kdf test-only --allow-test-kdf

printf 'public vista\n' >"$OUT/public.txt"
printf 'engineering notes\n' >"$OUT/engineering.txt"
printf '{"task":"pilot"}\n' >"$OUT/tasks.jsonl"
printf 'private-test\n' >"$OUT/private-test.txt"
printf 'audit-genesis\n' >"$OUT/audit.log"

"$BIN" import --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --partition public --input "$OUT/public.txt"
"$BIN" import --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --partition private --input "$OUT/engineering.txt"
"$BIN" import --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --partition private --input "$OUT/tasks.jsonl"
"$BIN" import --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --partition private --input "$OUT/private-test.txt"
"$BIN" import --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --partition restricted --input "$OUT/audit.log"

"$BIN" grant --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --subject guest --partition public --rights read
"$BIN" grant --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --subject auditor --partition restricted --rights read,append
"$BIN" grant --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --subject dev --partition private --rights read,write

{
  echo '== guest project =='
  "$BIN" project --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --subject guest
  echo '== auditor roles =='
  "$BIN" roles --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --subject auditor
  echo '== owner roles =='
  "$BIN" roles --container "$OUT/Project.prsm" --password "$PASS" --allow-test-kdf --subject owner
} | tee "$OUT/vistas.txt"

echo "SOVEREIGN_PILOT_OK out=$OUT" | tee "$OUT/RESULT.txt"
# Do not retain passwords in RESULT beyond this local script scope.
unset PASS
