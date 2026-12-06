# UNIVERSALIS 架构

2026-12-06。UNIVERSALIS 是现有 VOS 的总体架构名称，不是第二个操作系统。本仓库只实现 Phase 1 的独立 Prisma 原型，没有新的内核主线。

## 六层里，现在哪些是代码

| 层 | 职责 | 本阶段状态 |
|---|---|---|
| L1 微内核 | V-Kernel、MMU、IPC、Capability、调度 | 留在现有 Native 仓库。本阶段未改。 |
| L2 信息与系统服务 | Prisma、V-Seal、V-ID、V-Vault、V-Event、V-Audit、V-Package、V-Task | 只实现了宿主侧 Prisma Genesis 0.0.1。其余沿用原系统，没有新服务。 |
| L3 联邦与边界 | Federation、Bridge、Treaty | 沿用 Sovereignty / Puritas 已有实现。本阶段未改。 |
| L4 统一主体运行 | UEM、UER、UEA、UEP、UES、UEC、UECS | 只有名称预留，没有运行时。 |
| L5 演化与协作 | Evolutio、Genome、Constitution 等 | 没有实现。 |
| L6 应用 | V-Mail、VTX、AURUM、V-Lens、Hub | 仍在原 VOS 镜像里。本仓库不替换它们。 |

微内核里不放格式、推理、治理或经济逻辑。Prisma 现在是宿主机上的 Rust 库和命令行，不在 EL0 进程里。

## 档案和实现要分开

九份 Notion 链接在这个环境返回 404，本机也没有找到导出。下面把用户章程里的目标称作「章程要求」，把仓库里跑过的代码称作「已实现」。章程要求本身不是已实现功能。
