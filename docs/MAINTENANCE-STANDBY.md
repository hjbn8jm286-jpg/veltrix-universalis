# MAINTENANCE / STANDBY — 状态更新

日期：2026-12-08  

| 项 | 值 |
|---|---|
| 冻结源码（结项） | `57c5aa9` |
| 复测证据 | `8b1f049` |
| 结项 HEAD | `41abf15` |
| Hub 结项 | `#199` |
| `production_clearance` | `false` |

## 授权例外（当前）

用户已授权 **VELTRIX MAXIMA** + **短板升级**。  
本状态不再阻止对该授权范围内的深度研发；仍禁止未授权扩 scope。

进行中：`docs/MAXIMA-SHORTFALL-UPGRADE.md`（S1–S4 多方案；S3 PairSeal+HWM / S2 CAS / S1 Logical Zones 落地）。

## 仍须明确授权的事项

1. VERITAS 独立验收发现修复以外的产品化  
2. CONVERGENTIA / AURUM IV / V-Lens / V-Mail 接口合入主线  
3. Wire v2 五分区破坏性迁移  
4. 硬件 TPM / 付费资源 / 生产数据与私人记忆迁移  

红线不变：`production_clearance=false`。
