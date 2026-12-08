# SOVEREIGN 0.1.0 候选（开发侧）

日期：2026-12-08  
分支：`lumen-sovereign`  
性质：**隔离试点候选**，不是生产放行，不是 VERITAS 独立验收通过。

## 已验证（开发侧）

| 项 | 证据 |
|---|---|
| 多视界投影 | `persona-core/tests/sovereign_pilot.rs`：guest 仅 public；dev 见 private；auditor 在 restricted 盲写 |
| 编辑提案 | 同测：dev propose → owner approve |
| 文件主体 + 会议门 | MeetingFileGate 全相位；Autonomia 单次公开 Execute；散会撤权 |
| CLI 试点脚本 | `scripts/sovereign_pilot.sh` → `reports/sovereign-pilot-*` |
| 真实 MeetingService | `scripts/real_integration.py` + `tools/lumen-congress` → `reports/real-integration.txt`（host） |
| 隔离 Hub 试点 | `~/Veltrix-Workspace/projects/prisma-lumen-pilot/Project.prisma`（非生产） |
| 线格式 | 仍为 PRSM v1 |

## 分区映射（诚实）

首代容器仍三分区。试点语义映射：

| 章程分区 | 实际 |
|---|---|
| 公开信息 | `public` |
| 工程 / 任务 / 私人测试 | `private` 内不同对象名 |
| 审计证据 | `restricted` |

## 未完成 / 禁止宣称

- 未替换现有 Hub **生产** 数据、未迁私人记忆（隔离试点 ≠ 生产）  
- 未全面升级 V-Lens UI；MeetingFileGate 已由 host 适配对接 live MeetingService，仍非 native EL0 会议服务  
- 未实现 CONVERGENTIA `svc_prisma`（系统侧）  
- 无 VERITAS 独立通过结论  
- 无第二台物理机、无硬件防回滚  
- `production_clearance=false`，`live_market=0`

## 回滚

回到提交 `aaf980a` / `875326c` 之前的 CIRCULATIO 尖端即可；试点产物在 `reports/` 与忽略的 `*.prsm*`。
