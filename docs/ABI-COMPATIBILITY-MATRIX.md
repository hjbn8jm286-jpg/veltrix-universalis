# 接口矩阵

2026-12-06。只记录基线里已经能调用的接口。没有的接口写缺失，不写成已完成。

| 接口 | 现状 | 调用 | 权限与限制 | 测试 |
|---|---|---|---|---|
| Native IPC | EL0 服务经端点和共享内存消息 | 既有 `IpcMsg` | Capability 门控 | 主权与 Puritas 客户机日志 |
| Capability / 资源计数 | `SYSINFO_RESOURCES=7` | 壳命令 `res` | 需要 ConsoleAuthority，否则 -4 | `puritas-mercatus.txt` 的 caps/ipc/sockets |
| VFS | 只读启动盘加可写 `/data` | 壳与包服务 | 扇区耗尽后安装在恢复完成前返回错误 | 既有事务日志 EXIT:0 |
| V-Package | `veltrix.pkg`，Ed25519 签名包 | `u_pkg_gui` / 安装事务 | 日志重放后才对壳就绪 | 断电与扇区用例在旧日志里 |
| V-Federation | 域、目录、条约 | `svc_federation` | 深度上限；私密目录不外泄 | 主权 QEMU 报告 |
| Bridge | 宿主登记表加 Ubuntu SSH | 闸门脚本，不是客户机 SSH | 本轮 22 端口未开，未重跑 | 旧报告不能当本轮结果 |
| VTX | 操作 1–19 原布局；20–31 用 `MercatusIpcReq` | `veltrix.vtx` | `live_market=0`；现场标志被拒绝 | 宿主测试与客户机 `dispatch=ok` |
| V-Lens | 原生窗口加 entity 服务 | `u_vlens_gui` | 未交接的 Congressus 版本没有并入 | 窗口在镜像中；完整会议链不是本阶段新证据 |
| V-Vault / AURUM | `svc_aurum`，Olm v3 | `u_aurum_gui` | `clearance=false`。私人通信没有复制到本仓库 | 主权双机报告 |
| V-ID | 没有独立服务 | 无 | 不能写成已完成 | 无 |
| V-Event / V-Audit | 没有统一事件总线。VTX 有审计序号，AURUM 窗口有审计页 | 各应用自己的路径 | 不构成 UNIVERSALIS 事件层 | 无统一测试 |
| Hub 记忆 | `memory/SHARED.md` 与 hub 工具 | 文件和 MCP | 本阶段只做了文件副本和校验，没有改任务状态 | 见备份报告 |
| Prisma | 独立仓库 `prisma-core` 0.0.1 | 宿主库和 `prisma` 命令 | 测试身份 `test-not-vid`。未进内核 ABI | `cargo test` |
| 匿名映射 | `SYS_ANON_MAP=74`，`SYS_ANON_UNMAP=75` | 只在 `universalis-guest` | 窗口 `0x10000000..0x18000000`，用户读写、不可执行，单次最多 32 MiB | `u_memoria` |

74 和 75 是新编号。Puritas、Sovereignty 和 Horizon-Continue 的系统调用表停在 73 或 72，没有占用这两个号。已有的 1 到 73 没有改号。Persona 0.0.2 没有再增加系统调用。`u_persona` 只在被启动时运行，不进入启动服务表。
