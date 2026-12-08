# 对外工程接口交付（SOVEREIGN FINALIZATION）

日期：2026-12-08  
原则：**应用不得复制 Prisma 核心**；通过本仓 crate / CLI / 文档消费。  
冻结提交见 `docs/SOVEREIGN-FINALIZATION.md`。

---

## A. 向 V-Lens 提供

| 接口意图 | 宿主 API / 类型 | 源码入口 | 备注 |
|---|---|---|---|
| 文件主体注册 | `FileSubjectService::register` + `FileBinding::dormant` | `persona-core/src/file_subject.rs` | 所有者 `enable` 前不可 Provide |
| 参会 | `MeetingFileGate::{register,invite,authenticate,authorize,activate}` | `persona-core/src/meeting_file.rs` | 状态机；真实房间用 MeetingService HTTP（见 `scripts/real_integration.py`） |
| 结构化应答 | `FileReply` / `ReplyCode`；`FileQuery::{DescribeSelf,Provide,Integrity,...}` | `file_subject.rs` | 不执行文件字节为代码 |
| Spectrum 投影 | `Container::project` / CLI `prisma project` | `prisma-core` + `prisma-cli` | 按 subject 过滤分区 |
| Autonomia 动态授权 | `AutonomiaEngine::{delegate,apply,revoke_issued}` | `persona-core/src/autonomia.rs` | 模型建议不可单独放行 |
| 撤权及休眠 | `revoke_issued` / `revoke_matching`；`Runtime::sleep_all`；`MeetingFileGate::exit_and_revoke_temp` | `autonomia` / `entity` / `runtime` / `meeting_file` | 明文披露不可追回 |

编排参考（非 SDK 稳定 ABI）：`tools/lumen-congress`。

---

## B. 向 VOS CONVERGENTIA 提供

| 交付 | 内容 |
|---|---|
| Prisma Core 版本 | 本仓产品线 SOVEREIGN 0.1.0 **候选**；线格式仍 **PRSM v1**；crate `prisma-core` 0.1.0 |
| Native 服务依赖 | **不在本仓实现** `svc_prisma`；消费 CONVERGENTIA `veltrix.prisma` abi_rev=2（见 Convergentia `docs/UNITAS-WIRE-GUIDE.md`） |
| MEMORIA 依赖 | Native 路径需要 SYS 74/75；本仓 host 测试不依赖 MEMORIA |
| SDK / ABI | 线格式：`docs/PRISMA-FORMAT.md` / `docs/CORPUS-0.0.2-FORMAT.md`；SHM 头布局以 CONVERGENTIA 文档为准 |
| 原生集成说明 | 勿嵌入第二份 prisma-core；guest 用 `u_unitas_prisma_client` 模式；host 库路径指向本仓 tip |
| 安全回归要求 | 复跑 `docs/SECURITY-FINDINGS-CLOSURE.md` 五项用例；`cargo test -p prisma-core --offline`；KDF1 默认拒绝；双回滚限制保留 |

针脚关系：`docs/LUMEN-PIN-MATRIX.md`。

---

## C. 向 AURUM IV UNITAS 提供

| 交付 | 内容 |
|---|---|
| 原生文档接口 | 优先 CONVERGENTIA `veltrix.prisma`；host 回退可用本仓 `prisma-cli` / portable API |
| 分区授权接口 | `access::Grant` 位；CLI `grant`；SPECTRUM 后 ADMIN≠自动 READ |
| 文件主体接口 | `persona-core` FileSubject + MeetingFileGate；UNITAS 旧 tip `13929d8` **落后**本仓 tip — 升级应在 UNITAS 分支改依赖，**勿**改 puritas-maintenance 主树 |
| 格式兼容及迁移 | PRSM v1 兼容；无静默降 KDF；见证 `.prsm.auth` 必须与容器同策略恢复；`TransferManifest` 见 `circulatio` |

历史 UNITAS host 证据（`13929d8`）不可自动等同 LUMEN tip 行为。

---

## 禁止

- 各应用 vendoring / 复制改写 Prisma 核心逻辑  
- 把 host Meeting 对接写成 Native 全环  
- 在未升级针脚时混用 `13929d8` 与 LUMEN tip 的结论
