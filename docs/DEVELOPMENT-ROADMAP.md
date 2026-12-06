# 研发路线

只执行了 Phase 0 的核验和 Phase 1 的独立原型。Phase 2 到 Phase 7 没有开始。

| 阶段 | 状态 |
|---|---|
| Phase 0 Fundamentum | 已核对 Puritas、工作区和接口。Notion 九份档案未能读取。文档在 `docs/`。 |
| Phase 1 Prisma Genesis 0.0.1 | 宿主库、命令行、测试，以及一份未并入主线的客户机程序。第二台机器和整套历史回归还没有跑。 |
| Phase 2 Persona | 未开始。要等 V-ID 有真实接口，并且本阶段的客户机集成做完。 |
| Phase 3 Coniunctio | 未开始。Bridge 本轮没有新的实连。 |
| Phase 4 Evolutio | 未开始。修订链只是对象上的父指针，不是版本引擎。 |
| Phase 5 Organismus | 未开始。 |
| Phase 6 Symbiosis | 未开始。 |
| Phase 7 Civilitas | 未开始。`live_market` 保持 0。 |

客户机验证用的是 `universalis-guest` 工作区自己的启动盘，内核 EFI 复制自 Puritas，没有重编、也没有打开正在探测的磁盘。第二台机器的 22 端口仍然关着。整套历史回归会再占一份 QEMU，探测结束前不启动。
