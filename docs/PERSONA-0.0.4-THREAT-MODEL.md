# PERSONA 0.0.4 威胁模型

## 资产

文件主体绑定状态、授权分区明文、完整性证明、交互计数。

## 缓解

| 威胁 | 缓解 |
|---|---|
| 未授权文件自动成为主体 | 默认 `enabled=false`；仅 owner enable |
| 文件字节当代码执行 | 无解释器；`refuse_code_execution` |
| 越权读私人分区 | Prisma grant + portable READ 双重检查 |
| 提案路径提权 WRITE | 仅 `ProposeIntent` 回执；应用走 SPECTRUM approve |
| 休眠中仍服务 | `BadState` |
| 外部工具/金融 | 显式拒绝辅助，无调用点 |

## 未缓解 / 不做

Autonomia、会议凭证伪造面、模型提示注入（阶段 D）、生产放行。
