# 最终版本复测报告（开发侧）

日期：2026-12-08  
性质：冻结提交上的开发侧复测。**不是** VERITAS 独立验收。

## 归因

| 项 | 值 |
|---|---|
| 冻结前提交（不得把工作树结果归到此） | `aaf7cfa` |
| 冻结提交 | `<FILLED_AFTER_FREEZE>` |
| 复测命令出口 | `reports/final-regress-<stamp>/` |

## 命令

```sh
cd /Users/dangzihao/Veltrix-Prisma
git rev-parse HEAD   # 必须等于冻结提交
export CARGO_NET_OFFLINE=true
cargo build --release -p lumen-congress --offline
cargo test -p persona-core --offline
cargo test -p prisma-core --offline
bash scripts/sovereign_pilot.sh
bash scripts/veritas_regress.sh
# 五项安全关闭（Custodia）含于 prisma-core tests/custodia.rs
```

## 结果（复测后填写）

| 项 | 结果 | 证据 |
|---|---|---|
| 干净工作树 | PENDING | `git status` |
| persona-core | PENDING | |
| prisma-core（含五项 Custodia） | PENDING | |
| sovereign_pilot 多视界 | PENDING | guest/dev/auditor 不同投影 |
| real_integration | PENDING | MeetingService |
| VERITAS_REGRESS_OK | PENDING | 开发侧字样，非验收通过 |

## 多主体同一文件

`scripts/sovereign_pilot.sh` 与 `persona-core/tests/sovereign_pilot.rs`：同一容器上 guest 仅 public；dev 见 private；auditor 在 restricted 盲写。投影在库内按授权过滤，**不是**客户端 UI 隐藏冒充分区加密。

## 已知限制（保留）

- 容器与 `.prsm.auth` **同时**回滚到旧配对时，可能检测不到（见 `SECURITY-FINDINGS-CLOSURE.md`）。
- Meeting 实跑使用 TEST_ONLY KDF 试点包。
- Native EL0 全环不在本复测范围。

## 红线

`production_clearance=false` · `live_market=0` · `native_vos=0` · 无私人记忆迁移。
