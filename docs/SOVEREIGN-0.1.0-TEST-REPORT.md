# SOVEREIGN 0.1.0 开发侧测试报告

日期：2026-12-08  
Tip：`aaf7cfa`（+ 工作树真实对接 / VERITAS 预备）

| 命令 | 结果 |
|---|---|
| `cargo test -p persona-core --offline` | PASS（合计约 12） |
| `cargo test -p prisma-core --offline` | PASS（合计约 31） |
| `bash scripts/sovereign_pilot.sh` | `SOVEREIGN_PILOT_OK` |
| `python3 scripts/real_integration.py` | `result=PASS`（MeetingService `:7888`） |
| `bash scripts/veritas_regress.sh` | `VERITAS_REGRESS_OK`（开发侧；非验收通过） |

证据目录示例：`reports/veritas-regress-*` · `reports/real-integration.txt` · Hub pilot `evidence/real-integration/`。

非 VERITAS 独立验收。`production_clearance=false` · `live_market=0` · `native_vos=0`。
