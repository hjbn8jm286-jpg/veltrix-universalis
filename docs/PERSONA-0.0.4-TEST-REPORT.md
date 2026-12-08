# PERSONA 0.0.4 开发侧测试报告

命令：`cargo test -p persona-core --offline`；`cargo test -p prisma-core --offline`

| 套件 | 通过 |
|---|---|
| persona file_subject | 2 |
| persona loop_checks | 4 |
| prisma-core 合计 | 29 |
| **合计** | **35** |

历史四主体闭环仍通过；新增文件主体启用/拒绝/提供/完整性/提案意图用例通过。非 VERITAS 独立验收。
