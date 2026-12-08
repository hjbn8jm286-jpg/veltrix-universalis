# 最终版本复测报告（开发侧）

日期：2026-12-08  
性质：冻结提交上的开发侧复测。**不是** VERITAS 独立验收。

## 归因

| 项 | 值 |
|---|---|
| 冻结前提交（不得把工作树结果归到此） | `aaf7cfa` |
| 冻结提交 | `57c5aa979d755a3119dc63cbc8a5bdafae018a78`（`57c5aa9`） |
| 复测目录 | `reports/final-regress-20261208-164912/` |
| 结论字样 | `FINAL_REGRESS_OK`（开发侧） |

## 命令

```sh
cd /Users/dangzihao/Veltrix-Prisma
git rev-parse HEAD   # 57c5aa979d755a3119dc63cbc8a5bdafae018a78
export CARGO_NET_OFFLINE=true
cargo build --release -p prisma-cli -p lumen-congress --offline
cargo test -p persona-core --offline
cargo test -p prisma-core --offline
cargo test -p prisma-core --offline --test custodia
bash scripts/sovereign_pilot.sh
python3 scripts/real_integration.py
bash scripts/veritas_regress.sh
```

## 结果

| 项 | 结果 | 证据 |
|---|---|---|
| 冻结 tip | `57c5aa9` | `header.txt` |
| 构建 | PASS | `build.txt` |
| persona-core | PASS（合计 12） | `persona-core.txt` |
| prisma-core | PASS（合计 31） | `prisma-core.txt` |
| 五项 Custodia（`tests/custodia.rs` 6 项全绿） | PASS | `custodia.txt` |
| sovereign_pilot 多视界 | `SOVEREIGN_PILOT_OK` | `sovereign-pilot.txt` |
| real_integration | `result=PASS` · tip=`57c5aa9` | `real-integration.txt` |
| veritas_regress | `VERITAS_REGRESS_OK` | `veritas-regress.txt` |

## 多主体同一文件

`sovereign-pilot.txt` 同一 `Project.prsm`：

- guest：仅见 `public` 投影  
- auditor：`public/private=禁止访问`，`restricted=可补充`（盲写路径）  
- owner：三分区可管理  

库内按授权过滤；**不是**客户端 UI 隐藏冒充分区加密。Spectrum 单测 `projection_omits_unauthorized_partitions` 同步覆盖。

## 已知限制（保留）

- 容器与 `.prsm.auth` **同时**回滚到旧配对时可能检测不到。  
- Meeting 实跑试点包为 TEST_ONLY KDF。  
- Native EL0 全环不在本复测范围。

## 红线

`production_clearance=false` · `live_market=0` · `native_vos=0` · 无私人记忆迁移。
