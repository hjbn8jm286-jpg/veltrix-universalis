# 备份与恢复

2026-12-06。备份的是 Hub 共享记忆文件，不是 Git 仓库，也不是 AURUM 私人通信。

| 路径 | SHA-256 |
|---|---|
| `~/Veltrix-Workspace/memory/SHARED.md` | `98ed625a3507bb6d8872d0498af3332026506d9b3312ce4dc7262d6df78bd75f` |
| `~/Veltrix-Universalis/backup/SHARED.md` | 同一哈希 |
| `/tmp/universalis-restore/SHARED.md` | 同一哈希，`cmp` 通过 |

`backup/` 不进入 Prisma 的 Git 提交。Git 历史不能代替这份文件副本。

容器自身的恢复另有测试：损坏当前文件的校验后，`recover` 用同目录的上一代备份写回，私有分区原文仍能读出。这是容器备份，不是 Hub 备份。
