# SOVEREIGN 0.1.0 → VERITAS

开发侧候选包，**不是**验收通过结论。

## 一键复跑

```sh
cd /Users/dangzihao/Veltrix-Prisma
bash scripts/veritas_regress.sh
# 或拆开：
cargo test -p persona-core --offline
cargo test -p prisma-core --offline
bash scripts/sovereign_pilot.sh
# MeetingService :7888 在线时：
python3 scripts/real_integration.py
```

## 必读

| 文档 | 用途 |
|---|---|
| `docs/SOVEREIGN-0.1.0.md` | 候选范围与禁止宣称 |
| `docs/REAL-INTEGRATION.md` | 真实 MeetingService 对接 |
| `docs/LUMEN-PIN-MATRIX.md` | tip vs UNITAS `13929d8` vs CONVERGENTIA |
| `docs/SOVEREIGN-0.1.0-TEST-REPORT.md` | 开发侧测试报告 |

## 开发侧已有证据（2026-12-08）

| 层 | 结果 | 位置 |
|---|---|---|
| `persona-core` offline | PASS（合计 12） | `reports/persona-core-regress.txt` |
| `prisma-core` offline | PASS（合计 31） | `reports/prisma-core-regress.txt` |
| `sovereign_pilot.sh` | `SOVEREIGN_PILOT_OK` | `reports/sovereign-pilot-*` |
| live MeetingService | `result=PASS` | `reports/real-integration.txt` |
| Hub 隔离试点 | `Project.prisma` result PASS | `~/Veltrix-Workspace/projects/prisma-lumen-pilot/` |

## VERITAS 请独立判定

请勿把下列字样写成生产放行：

- `SOVEREIGN_PILOT_OK`
- `LUMEN_REAL_INTEGRATION` / `result=PASS`
- Hub bus handoff `#194`

红线仍生效：`production_clearance=false` · `live_market=0` · `native_vos=0` · 无私人记忆迁移。
