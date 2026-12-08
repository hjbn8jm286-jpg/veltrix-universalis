# CORPUS 0.0.2 格式规范（冻结草案）

专项：VELTRIX PRISMA — LUMEN SOVEREIGN  
阶段：A — CORPUS 0.0.2  
冻结日期：2026-12-08  
线格式：容器版本 **1**（与 Genesis 0.0.1 字节兼容）  
产品版本：CORPUS **0.0.2**

本文件完善并冻结 Genesis 规范中已实现且本阶段新增的部分。未经验证的能力标记为不支持，不得用字段冒充。

## 1. 文件魔数与版本

| 字段 | 规则 |
|---|---|
| 魔数 | ASCII `PRSM`（4 字节） |
| 文件版本 | `u16` 小端，当前仅接受 `1` |
| 产品阶段 | 库常量 `CORPUS` / `0.0.2`，**不写入**兼容头，避免强迫旧容器迁移 |
| 未知版本 | 拒绝打开 |

## 2. 后缀策略

| 后缀 | 策略 |
|---|---|
| `.prsm` | 唯一规范写入与打开后缀 |
| `.prisma` | 历史候选名；CORPUS 0.0.2 **拒绝**作为打开后缀；正式别名须另授权并仍要求魔数为 `PRSM` |

不得仅凭后缀宣称格式；必须以魔数与版本为准。

## 3. 字节序与 Unicode

- 多字节整数：小端，另有 ULEB128 处除外。
- 文本：严格 UTF-8；非法 UTF-8 拒绝。
- Map 键：按原始 UTF-8 字节严格递增；重复键拒绝。

## 4. 长度编码

- PBE 中文本/字节/数组/Map 长度：最短无符号 ULEB128。
- 非最短整数编码拒绝（`NonMinimal`）。
- 整数溢出拒绝（`Overflow`）。
- 容器正文长度：头内 `u32` 小端；超限或截断拒绝。

## 5. PBE 类型（已核验）

| 标签 | 类型 | 状态 |
|---|---|---|
| 0 | Null | 支持 |
| 1 | Bool | 支持（仅 0/1） |
| 2 | Int（zigzag + ULEB） | 支持 |
| 3 | Uint（ULEB） | 支持 |
| 4 | Text UTF-8 | 支持 |
| 5 | Bytes | 支持 |
| 6 | Array | 支持 |
| 7 | Map（文本键） | 支持 |
| 8 | Reference（16 字节） | 支持 |
| 9 | Timestamp（int64 ms LE） | 支持 |
| 其他 | — | 拒绝 |

限额：深度 ≤ 32；单值 ≤ 16 MiB；集合 ≤ 100000。无浮点。确定性规范化编码：相同逻辑值产生相同字节。

## 6. 文件头布局

小端：

| 偏移 | 内容 |
|---|---|
| 0 | 魔数 `PRSM` |
| 4 | 版本 `u16 = 1` |
| 6 | KDF 编号 `u16` |
| 8 | 盐 16 字节 |
| 24 | 正文长度 `u32` |
| 28 | PBE 正文 |
| 正文后 | Ed25519 签名 64 字节 |
| 最后 | HMAC-SHA256 32 字节 |

签名覆盖魔数、版本、KDF、盐与正文。HMAC 覆盖签名前全部字节。

## 7. 对象三重身份

| 身份 | 定义 | 可变条件 |
|---|---|---|
| Object ID | 16 字节长期身份 | 重命名/移动/编辑/再授权不无条件改变；`import` 新副本分配新 ID |
| Content Hash | SHA-256(逻辑载荷) | 内容变化必须更新 |
| Revision ID | SHA-256(Object ID ‖ parent_or_32×0 ‖ Content Hash ‖ seq_le64) | 每次修订更新 |

三者不得混用。独立副本 ≠ 同步副本：`import` 产生新 Object ID。

敏感内容哈希：加密分区内的 Content Hash 不得无条件进入公开投影；`object_index_projected` 对不可导出项清零。

## 8. 分区索引与对象索引

分区逻辑 ID（首代固定名，具真实密钥边界）：

- `public` — 明文载荷  
- `private` — 独立数据密钥  
- `restricted` — 独立数据密钥  

每分区记录：Partition ID、Class、对象计数、是否加密。  
对象索引项：Object ID、Revision ID、Content Hash（按导出策略）、name、kind、type、body_len。

隐藏/嵌套分区：本阶段不实现。

## 9. 数据块（大文件）

| kind | 含义 |
|---|---|
| `raw` | body = 逻辑载荷；Content Hash = SHA-256(body) |
| `chunked` | body = Chunk Manifest（PBE）；Content Hash = SHA-256(完整逻辑载荷) |

Chunk Manifest v1 字段（canonical map）：`v`、`chunk_size`、`total_len`、`chunks[]`（`index`/`hash`/`data`）。

- 默认块大小：256 KiB（可在 4 KiB…1 MiB 显式指定）
- ≥ 256 KiB 自动分块；亦可 `import_chunked` 强制
- 支持按块随机读取
- 压缩/跨域去重：本阶段不实现；不得跨分区共享敏感指纹
- 内联 manifest 仍受单值 16 MiB 限制；外置块存储留给后续阶段

## 10. 引用关系与修订结构

- PBE tag 8：16 字节对象引用
- 记录字段 `parent`：父 Revision ID 或 Null
- 修订链仅表达对象演化，不替代 Git / Evolutio

## 11. 完整性与授权记录

- 容器 HMAC + Ed25519
- 分区 AEAD：XChaCha20-Poly1305；关联数据含分区名与代数
- `.auth` 见证：授权世代与撤权；非硬件防回滚
- KDF 1 = TEST_ONLY（默认拒绝）；KDF 2 = Argon2id 19 MiB 部署候选

## 12. 扩展兼容

- 未知容器版本 / 未知 KDF / 未知 PBE 标签 / 未知 manifest `v`：拒绝
- 不得自动迁移旧容器到未验证新版本
- L3 Sovereign / L4 Sealed：明确返回不支持

## 13. 非目标（本阶段）

SPECTRUM 投影、Blind Write、Proposal、Persona、Autonomia、独立 GUI、跨平台第二机验收、Hub 生产迁移、svc_prisma 系统服务（属 CONVERGENTIA 协调面）。
