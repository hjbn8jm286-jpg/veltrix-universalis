# VERITAS 独立验收交接 — LUMEN SOVEREIGN FINALIZATION

日期：2026-12-08  
仓库：`/Users/dangzihao/Veltrix-Prisma` · 分支 `lumen-sovereign`  
开发侧状态：**冻结并交接**。本文 **不是** VERITAS 通过结论。

> 历史说明：本文件此前记录 UNIVERSALIS Persona 0.0.2 客户机材料；该内容已被 LUMEN SOVEREIGN 交接取代。旧 UNIVERSALIS 路径仍以当时仓库/镜像为准，不并入本专项通过声明。

## 1. 最终源码提交

| 项 | 值 |
|---|---|
| 冻结前提交 | `aaf7cfa` Deliver SOVEREIGN 0.1.0 isolated pilot candidate |
| 冻结提交 | `57c5aa979d755a3119dc63cbc8a5bdafae018a78`（`57c5aa9`） |
| 证据提交（复测归因） | `8b1f049e8282c84a4708c9b56cc3cec5b55f8149`（`8b1f049`）；指针提交 `a0c1299` |

```sh
git -C /Users/dangzihao/Veltrix-Prisma rev-parse HEAD
git -C /Users/dangzihao/Veltrix-Prisma status --porcelain   # 应为空（交接完成后）
```

## 2. 交付清单

| # | 材料 | 路径 |
|---|---|---|
| 1 | 最终源码提交 | 见上 |
| 2 | 六阶段功能验收矩阵 | `docs/STAGE-ACCEPTANCE-LEDGER.md` |
| 3 | 正式格式规范 | `docs/PRISMA-FORMAT.md` · `docs/CORPUS-0.0.2-FORMAT.md` |
| 4 | API / SDK 规范 | `docs/EXTERNAL-INTERFACE-DELIVERY.md` · 各 crate 源码 |
| 5 | 安全威胁模型 | `docs/THREAT-MODEL.md` · `docs/*-THREAT-MODEL.md` · `docs/AUTONOMIA-0.0.5-THREAT-MODEL.md` |
| 6 | 完整开发侧回归 | `docs/FINAL-REGRESSION-REPORT.md` · `reports/` |
| 7 | MeetingService 实跑 | `docs/MEETING-SERVICE-ACCEPTANCE.md` · `reports/real-integration.txt` |
| 8 | 动态授权对抗 | `docs/AUTONOMIA-0.0.5-THREAT-MODEL.md` · Meeting ADV_* 行 · `lumen-congress adversarial` |
| 9 | 跨平台测试 | `docs/CIRCULATIO-0.0.6.md`（**PARTIAL**：缺第二物理机） |
| 10 | 性能基准 | `docs/PERFORMANCE.md`（基线文档；本轮未新跑大规模 bench） |
| 11 | 原始日志 | `reports/real-integration.txt` · `reports/veritas-regress-*` · `reports/final-regress-*` |
| 12 | 已知限制 | `docs/CORPUS-0.0.2-KNOWN-LIMITATIONS.md` · 总账 PARTIAL 行 · 双回滚 |
| 13 | 可复现构建 | 见下节 |
| 14 | SHA256SUMS | `SHA256SUMS` · `SHA256SUMS.lumen-real.txt` |
| 15 | 回滚方案 | 见下节 |
| 16 | 本交接 | `docs/VERITAS-HANDOFF.md` |
| — | 总索引 | `docs/SOVEREIGN-FINALIZATION.md` |

## 3. 可复现构建与复测

```sh
cd /Users/dangzihao/Veltrix-Prisma
git checkout lumen-sovereign
git rev-parse HEAD   # = 冻结提交
export CARGO_NET_OFFLINE=true
cargo build --release -p prisma-cli -p lumen-congress --offline
cargo test -p prisma-core --offline
cargo test -p persona-core --offline
bash scripts/sovereign_pilot.sh
# MeetingService 必须监听 :7888
python3 scripts/real_integration.py
bash scripts/veritas_regress.sh
```

工具链：本机 `rustc`/`cargo`（offline registry cache）。

## 4. 回滚方案

1. 代码：`git checkout aaf7cfa` 回到隔离试点候选；或 `git checkout 875326c` 回到 auth-ignore 后 / CIRCULATIO 尖端前按需选择。  
2. Hub 隔离试点：删除或冻结 `~/Veltrix-Workspace/projects/prisma-lumen-pilot/`（从未写入生产私人记忆）。  
3. 容器：丢弃 `*.prsm` / `*.prsm.auth` 试点产物；注意双回滚限制。

## 5. 开发侧 vs VERITAS

| | 开发侧 | VERITAS |
|---|---|---|
| 本轮 | 冻结、复测、交接材料齐全 | **待独立判定** |
| 禁止 | 把 `VERITAS_REGRESS_OK` / `result=PASS` 写成生产放行 | — |

## 6. 红线

`production_clearance=false` · `live_market=0` · `native_vos=0` · 无 Hub 生产迁移 · 无私人记忆迁移 · 不宣布 Native 全环通过。
