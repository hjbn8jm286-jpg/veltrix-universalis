# LUMEN pin matrix（host 真实对接后）

日期：2026-12-08  
范围：只记录本仓与外部系统的**针脚关系**，不宣称 native EL0 全环通过。

| 消费方 | 当前针脚 | 本仓 tip | 路径 | 状态 |
|---|---|---|---|---|
| UNITAS `PERSONA-FILE-CONGRESS` | Universalis host `13929d8` | — | aurum-unitas deliveries | 历史 PASS（旧 tip） |
| LUMEN `real_integration` | **本仓** `persona-core` / `prisma-core` | `aaf7cfa` + 工作树对接代码 | `tools/lumen-congress` | **PASS** host MeetingService |
| CONVERGENTIA `veltrix.prisma` | abi_rev=2 SHM `PRSM` | 系统侧，不在本仓实现 | `UNITAS-WIRE-GUIDE` | svc 证据在 CONVERGENTIA |
| CONVERGENTIA `veltrix.persona` | abi_rev=2 SHM `PERS` | 同上 | 同上 | 未由本仓替换 UNITAS 内嵌 runtime |
| Hub 生产 `Project.prisma` | — | — | — | **未创建** |
| Hub 隔离试点 | pilot card JSON | tip `aaf7cfa` | `~/Veltrix-Workspace/projects/prisma-lumen-pilot/` | **PASS** 隔离 |

## 诚实差分

- LUMEN tip **超前** UNITAS 所钉的 `13929d8`（AUTONOMIA / CIRCULATIO / MeetingFileGate）。
- 真实对接走 **host in-process** 库，不是 guest `u_unitas_prisma_client` / `u_persona_svc_probe`。
- 若 UNITAS 要吃 LUMEN tip：应在 **UNITAS 自己的分支** 改 path 依赖，**不要**改 `puritas-maintenance` 主树；本仓只提供可复用 crate。

## 红线

`production_clearance=false` · `live_market=0` · `native_vos=0` · `private_memory_migrated=0`
