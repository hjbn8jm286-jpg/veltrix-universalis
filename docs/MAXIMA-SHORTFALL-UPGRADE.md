# MAXIMA — Prisma 短板升级研究

日期：2026-12-08  
授权：用户要求短板升级 + VELTRIX MAXIMA 总纲  
基线：冻结 `57c5aa9` / HEAD 待机后新分支工作  
红线：`production_clearance=false` · 不迁生产/私人记忆 · 不伪造测试 · 不擅自扩硬件/付费权限

开发侧研究 ≠ VERITAS 通过。

---

## 短板清单（升级目标）

| ID | 短板 | 现状 |
|---|---|---|
| S1 | 三分区 vs 章程五区 | v1 仅 public/private/restricted；五区靠语义映射 |
| S2 | 大文件 | 分块仍受 PBE 16 MiB 内联上限；无外置块存储 |
| S3 | 双回滚 | 容器+`.auth` 成对换旧可能检测不到（已文档化） |
| S4 | 生态薄 | CLI 视界弱于独立阅读器；跨机实测不足 |

---

## S3 双回滚 — 三方案（优先落地）

| 方案 | 架构 | 安全性 | 性能 | 扩展性 | 维护成本 | 裁决 |
|---|---|---|---|---|---|---|
| **S3-A PairSeal** | `.auth` 绑定容器 HMAC；**拒绝 StaleAuth**；允许 AuthForward（旧容器+新 auth，Custodia 恢复） | 抗陈旧 auth；AuthForward 需 HWM 补成对回滚 | O(1) MAC | PRAU v2 | 低 | **主实现** |
| **S3-B LocalHighWater** | 旁路 `.prsm.hwm` 记录曾见最高 (gen, auth_gen, mac) | 抗成对回滚（删 hwm 则降级） | O(1) | 可换 Hub 远程水位 | 中 | **并存增强** |
| **S3-C 外部单调账本** | TPM/Hub append-only epoch | 最强 | 依赖外部 | 跨设备 | 高；可能触红线 | **研究保留**，本轮不强制硬件 |

形式化不变量：

- **I-PAIR**：`Open(C,A) ⇒ MAC(C)=A.container_mac ∧ VerifyAuth(A)`  
- **I-ASYM**：仅替换 C 或仅替换 A ⇒ Open 失败  
- **I-HWM**：若 hwm 存在且可信，则 `gen(C)≥hwm.gen ∧ auth_gen≥hwm.auth_gen`（严格：mac 集合曾见）  
- **I-DUAL-LIMIT**：无 hwm/外部账本时，成对旧 (C′,A′) 仍可能 Open —— **不得宣称已消灭**

验收：属性/对抗测试覆盖非对称回滚；成对回滚在启用 hwm 时拒绝；关闭 hwm 时行为与文档一致。

---

## S2 大文件 — 三方案

| 方案 | 架构 | 安全性 | 性能 | 扩展性 | 维护 | 裁决 |
|---|---|---|---|---|---|---|
| **S2-A External CAS** | 旁路内容寻址块目录；容器仅存清单 | 块哈希钉死；分区仍隔离 | 顺序 IO 友好 | 易接 TransferManifest | 中 | **主候选实现** |
| **S2-B 提高内联上限 + 流式 AEAD** | 放大 MAX_BYTES / 流式密封 | 单文件内存压力大 | 峰值内存差 | 差 | 低但危险 | 否决为默认 |
| **S2-C Packfile 多容器** | 多 `.prsm` 分卷 | 卷间一致性难 | 可变 | 复杂 | 高 | 长期研究 |

不变量：**I-CAS** 装配后 content_hash 与对象三重身份一致；缺块/错块 ⇒ Integrity；块不可跨分区复用密钥。

---

## S1 五区 — 三方案

| 方案 | 架构 | 安全性 | 性能 | 扩展性 | 维护 | 裁决 |
|---|---|---|---|---|---|---|
| **S1-A Wire v2 五分区** | 新线格式原生五区 | 清晰 | 需迁移 | 好 | 高（破坏性） | **竞争设计并存**（规范先行） |
| **S1-B Logical Zones** | v1 三分区 + zone 命名空间/投影 | 不破线格式 | 好 | 中 | 低 | **主实现** |
| **S1-C 角色投影伪区** | 仅 Spectrum 角色过滤，无 zone 类型 | 弱 | 最好 | 差 | 最低 | 不足以上升为突破 |

章程映射（S1-B）：

| 章程区 | 存储分区 | 对象前缀 |
|---|---|---|
| 公开信息 | public | `zone/public/` |
| 工程 | private | `zone/engineering/` |
| 任务 | private | `zone/tasks/` |
| 私人测试 | private | `zone/private-test/` |
| 审计证据 | restricted | `zone/audit/` |

不变量：**I-ZONE-ISO** zone 投影不得泄露未授权存储分区明文。

---

## S4 生态 — 三方案

| 方案 | 说明 | 裁决 |
|---|---|---|
| S4-A 强化 host CLI 阅读器（project/roles/export-vista） | 低成本真证据 | **本轮做** |
| S4-B 独立 GUI 阅读器 | 产品面大 | 另授权 |
| S4-C Native EL0 阅读器 | 依赖 CONVERGENTIA | 接口交接，不伪造全环 |

---

## 竞争与融合政策

- S3-A + S3-B 并存；S3-C 仅文档。  
- S2-A 与现有内联 chunked 并存（显式 API 选择）。  
- S1-A 规范草案与 S1-B 实现并存，禁止静默改 v1 魔数行为。  

## 极限测试清单

- 模糊：PRAU/PRSM 头与 PBE  
- 故障：写中断、缺 auth、缺块、hwm 删除  
- 对抗：非对称回滚、成对回滚±hwm、跨分区块嫁接  
- 并发：同容器多打开 save Conflict（已有世代）扩展  

## 版本记录

本轮实现落在 `lumen-sovereign` 新提交，**不回写**宣称冻结 `57c5aa9` 行为变更；对接方按新 tip 针脚升级。
