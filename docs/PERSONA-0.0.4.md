# PERSONA 0.0.4

专项：VELTRIX PRISMA — LUMEN SOVEREIGN 阶段 C  
库：`persona-core` **0.0.4**  
原则：**不重写** Persona Runtime；文件默认静态，所有者显式启用后才具受限主体能力。

## 复用

| 组件 | 状态 |
|---|---|
| `runtime::Runtime` | 原样复用（唤醒/休眠/投递/预算） |
| `entity::Kind::PrismaFile` | 复用 |
| `vid` 持有证明 | 复用；≠ 容器 test-not-vid；≠ 内核身份 |
| `prisma-core` portable / SPECTRUM | 提供分区读取与提案意图边界 |

## 新增 `file_subject`

- `FileBinding`：Entity ID ↔ container/object，默认 `enabled=false`
- `enable` / `disable`：仅 owner_entity
- 一代能力：DescribeSelf、AnswerPartitions、Provide、Integrity、AuthRequest、ProposeIntent
- 硬拒绝辅助：`refuse_code_execution` / `refuse_network_and_tools` / `refuse_finance`
- 休眠中查询返回 `BadState`；未启用以 `Disabled` 拒绝

## 明确非目标

- 第二套 Runtime / 独立大模型 / 自动执行文件代码  
- Autonomia 动态授权引擎（阶段 D）  
- V-Lens 全面参会（阶段 F 最小接口另做）  
- `live_market` / 真实金融 / MedCore 改动  
