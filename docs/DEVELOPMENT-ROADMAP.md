# 研发路线

Phase 0 核验与 Phase 1 Genesis 0.0.1 已完成（历史）。LUMEN SOVEREIGN 将路线收敛为 CORPUS→SPECTRUM→PERSONA→AUTONOMIA→CIRCULATIO→SOVEREIGN。

| 阶段 | 状态 |
|---|---|
| Phase 0 Fundamentum | 已核对。Notion 直链仍 404；以 Hub 授权摘要与本机文档为准。 |
| Phase 1 Prisma Genesis 0.0.1 | 宿主库、CLI、安全核心、客户机探针（侧分支）。 |
| CORPUS 0.0.2 | 已完成（`e151e5a`）：格式冻结、三重身份、分块索引、投影哈希策略。 |
| SPECTRUM 0.0.3 | 已完成（`ac5d9f1`）：投影、盲写、提案、ADMIN≠自动 READ。 |
| PERSONA 0.0.4 | 已完成（`c800f61`）：`file_subject` 绑定复用 Runtime。 |
| **AUTONOMIA 0.0.5** | **已完成**：委托天花板 + 确定性决策 + 单次/议题/撤权。 |
| **CIRCULATIO 0.0.6** | **已完成**：独立 CLI 扩展 + TransferManifest；本地打开不依赖 Bridge。 |
| **SOVEREIGN 0.1.0** | **开发侧候选**：隔离多视界/盲写/提案/会议门+Autonomia 撤权；Hub 生产未做。 |
| Civilitas / live_market | `live_market=0`。 |

客户机验证用的是 `universalis-guest` 工作区自己的启动盘，内核 EFI 复制自 Puritas，没有重编、也没有打开正在探测的磁盘。第二台机器的 22 端口仍然关着。整套历史回归会再占一份 QEMU，探测结束前不启动。
