# PRAU v2 PairSeal（MAXIMA S3-A）

## 线格式

`PRAU` | `u16=2` | container_id(16) | auth_generation(u64) | container_mac(32) | bound_generation(u64) | rev_count | revocations… | HMAC-32

v1 仍可读（无 mac / bound_generation）。

## 打开判定

| 情况 | 结果 |
|---|---|
| mac 匹配 | BoundOk |
| mac 不匹配且 `container.generation < auth.bound_generation` | AuthForward（bak + 新 auth） |
| mac 不匹配且容器世代 ≥ bound | StaleAuth → Integrity |

## HighWater（S3-B）

旁路 `.prsm.hwm`。成对旧备份在保留 hwm 时 `Denied`。删除 hwm 则退回 I-DUAL-LIMIT（成对旧备份仍可能打开——**不得宣称已消灭**）。

AuthForward 时若 `auth_generation >= hwm.auth_generation` 允许打开（Custodia 恢复）。
