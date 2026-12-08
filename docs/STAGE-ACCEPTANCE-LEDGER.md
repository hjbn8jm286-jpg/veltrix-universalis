# 六阶段验收总账（开发侧）

日期：2026-12-08  
判定方：开发侧自检。**不是** VERITAS 独立验收。  
冻结前提交基线：`aaf7cfa`；最终冻结提交见 `docs/SOVEREIGN-FINALIZATION.md`。

图例：`DONE` 已实现并有测试 · `PARTIAL` 部分 · `MISSING` 未实现 · `HOST` 仅宿主 · `NATIVE` 需 CONVERGENTIA/EL0

---

## 1. CORPUS 0.0.2 — `e151e5a`

| 项 | 内容 |
|---|---|
| 原始要求 | 分块索引、对象三重身份、PBE 自主编码、分区权限、线格式 v1 兼容 |
| 实际实现 | `prisma-core`：`chunk` / `object` / `pbe` / `corpus` / `access`；IdentityTriple（object/content/revision） |
| 对应源码 | `prisma-core/src/{chunk,object,pbe,corpus,access,portable,container}.rs` |
| 测试命令 | `cargo test -p prisma-core --offline`；含 `tests/corpus.rs` `tests/custodia.rs` |
| 原始证据 | `docs/CORPUS-0.0.2-*.md`；提交 `e151e5a` / handoff `734c68b` |
| 剩余缺口 | 无外置块存储；16 MiB 单对象上限；无压缩/跨域去重；`.prisma` 后缀不可开；无第二物理机 |

---

## 2. SPECTRUM 0.0.3 — `ac5d9f1`

| 项 | 内容 |
|---|---|
| 原始要求 | 多视界投影、盲写、编辑提案、ADMIN≠自动 READ |
| 实际实现 | `Container::project` / `role_on`；`blind_append`+收据去重；`propose/approve/reject`；`OWNER_RIGHTS` |
| 对应源码 | `prisma-core/src/{project,blind,proposal,access}.rs`（及 container 接线） |
| 测试命令 | `cargo test -p prisma-core --offline --test spectrum` |
| 原始证据 | `docs/SPECTRUM-0.0.3*.md`；提交 `ac5d9f1` |
| 剩余缺口 | 投影是库级过滤，不是独立 GUI 阅读器；盲写不提供历史明文回读 |

---

## 3. PERSONA 0.0.4 — `c800f61`

| 项 | 内容 |
|---|---|
| 原始要求 | 文件主体绑定、所有者启用、一代能力、硬拒绝（代码/网络/金融） |
| 实际实现 | `FileSubjectService` 复用单一 `Runtime`；Provide/Describe/Integrity/AuthRequest/ProposeIntent |
| 对应源码 | `persona-core/src/file_subject.rs` `runtime.rs` `vid.rs` |
| 测试命令 | `cargo test -p persona-core --offline`（含 file_subject / loop） |
| 原始证据 | `docs/PERSONA-0.0.4*.md`；提交 `c800f61` |
| 剩余缺口 | 非独立 OS 进程文件服务；文件包常用 TEST_ONLY KDF；`test-not-vid` 适配器 |

---

## 4. AUTONOMIA 0.0.5 — `aaf980a`

| 项 | 内容 |
|---|---|
| 原始要求 | 动态自主授权、委托天花板、临时授权、撤销、模型建议不可单独放行 |
| 实际实现 | `AutonomiaEngine`：Standing/Timed/Topic/Task/SingleUse/Conditional；`revoke_issued` |
| 对应源码 | `persona-core/src/autonomia.rs` |
| 测试命令 | `cargo test -p persona-core --offline --test autonomia` |
| 原始证据 | `docs/AUTONOMIA-0.0.5*.md`；`docs/AUTONOMIA-CIRCULATIO-TEST-REPORT.md` |
| 剩余缺口 | 无持久化策略库；披露明文不可追回（文档化） |

---

## 5. CIRCULATIO 0.0.6 — `aaf980a`

| 项 | 内容 |
|---|---|
| 原始要求 | 跨平台流通清单、独立 CLI、不依赖 V-Lens 本地打开 |
| 实际实现 | `TransferManifest` 按块校验；CLI `stage|roles|project|blind-append|propose|transfer-manifest` |
| 对应源码 | `prisma-core/src/circulatio.rs`；`prisma-cli` |
| 测试命令 | `cargo test -p prisma-core --offline`；`bash scripts/sovereign_pilot.sh` |
| 原始证据 | `docs/CIRCULATIO-0.0.6.md` |
| 剩余缺口 | **PARTIAL**：目标平台列表 ≠ 第二台物理机实测；交叉编译成功 ≠ 运行成功 |

---

## 6. SOVEREIGN 0.1.0 Candidate — `aaf7cfa` + 冻结提交

| 项 | 内容 |
|---|---|
| 原始要求 | 隔离试点、会议门、多视界实测、真实对接（本专项后续） |
| 实际实现 | `MeetingFileGate`；`sovereign_pilot`；host `lumen-congress` ↔ MeetingService `:7888`；隔离 Hub pilot |
| 对应源码 | `persona-core/src/meeting_file.rs`；`tools/lumen-congress`；`scripts/real_integration.py`；`scripts/veritas_regress.sh` |
| 测试命令 | 见 `docs/FINAL-REGRESSION-REPORT.md` |
| 原始证据 | `docs/SOVEREIGN-0.1.0*.md`；`docs/REAL-INTEGRATION.md`；`reports/real-integration.txt` |
| 剩余缺口 | **非** VERITAS 通过；**非** Hub 生产；**非** Native EL0 全环；三分区映射五区章程仅为语义映射 |

---

## 能力矩阵（重点项）

| 能力 | 状态 | 说明 |
|---|---|---|
| PBE 自主编码 | DONE | `prisma-core/src/pbe.rs`；未知标签拒绝 |
| 对象三重身份 | DONE | object / content hash / revision |
| 独立分区加密 | DONE | public/private/restricted 分钥；非 UI 隐藏 |
| 细粒度读写权限 | DONE | READ/APPEND/WRITE/GRANT/ADMIN；缺省拒绝 |
| V-ID 真实认证 | PARTIAL | Ed25519 持有证明 + session；**非**内核 V-ID 服务；容器适配 `test-not-vid` |
| 多重信息投影 | DONE | `project` 按授权过滤分区对象 |
| 盲写 | DONE | `blind_append` + 收据；不可读历史明文 |
| 编辑提案 | DONE | propose/approve/reject/stale base |
| 大文件分块 | PARTIAL | `chunk` + chunked import；仍 16 MiB 对象上限；无外置块存储 |
| 增量处理 | PARTIAL | TransferManifest 块级校验；非完整增量同步协议 |
| 文件修订 | DONE | `revision_id` 链 |
| 文件主体化 | DONE | `Kind::PrismaFile` + FileSubjectService |
| 动态自主授权 | DONE | AutonomiaEngine |
| 临时授权撤销 | DONE | revoke_issued + MeetingFileGate exit |
| 跨平台流通 | PARTIAL | TransferManifest + CLI；缺第二物理机/全平台运行证据 |
| 独立阅读器及编辑 | PARTIAL | CLI `project`/`roles`/propose；**无**独立 GUI 阅读器产品 |

---

## 诚实声明

阶段名称存在 ≠ 该阶段章程全部能力完成。上表 `PARTIAL`/`MISSING` 不得在对外材料中改写为 DONE。
