# Persona 0.0.2 设计差距

这次没有重新打开 Notion。对照用的是已经同步进共享记忆的 Prisma 档案正文，记录 `8b5ed8d4d1b95268`。36 章 Hub 总纲没有在这次逐章重读。档案里的会议、自主授权和模型推理仍是候选，不是本轮验收范围。

`PERSONA_OK` 只表示客户机上的 `u_persona` 跑完四主体闭环，并且冷重启后仍拒绝已撤销授权。它不表示下面标成 design-only 或 blocked 的能力已经实现。

标记含义：

| 标记 | 含义 |
|---|---|
| native-live | 客户机进程实际跑过，并有本轮日志 |
| native-component | 链进客户机的库里有这段代码，客户机日志没有单独覆盖 |
| host-bridge | 只在 macOS 宿主测试或宿主工具里验证 |
| test-only | 依赖测试策略、测试适配器或测试口令 |
| design-only | 规格里写过，仓库里没有可调用实现 |
| blocked | 明确不做，也不预留可调用入口 |

## 已实现的 UEM

native-component，闭环路径为 native-live。一条主体记录有身份号、种类、身份引用、生命周期、授权世代、能力位、是否私有列出、端点号。第一代种类是工程、Prisma 文件、服务、契约。四个主体在同一个 `u_persona` 进程里。文件主体不会变成独立程序。

人类、Agent、应用和设备没有做成可用种类。这是 design-only。

## 已实现的 UER

native-component。客户机闭环实际走到唤醒、请求、接受、执行、核对、撤销和全体休眠。证据正文必须是 `task-body`。

宿主 `loop_checks` 另外验证：未唤醒返回 `BadState` 且预算仍是 2；无跨主体授权返回 `Denied` 且预算仍是 2；同一消息第二次返回第一次的证据且只扣一次预算；休眠后返回 `BadState`；唤醒后预算已是 0 则返回 `Budget`。这些拒绝是 host-bridge。客户机日志不打印这些错误码。

没有模型调用。服务主体只比较文件主体交回的字节。

## 已实现的 UEA

native-component，私有列出在闭环里会执行。目录保存身份号、名字、端点号和是否私有。没有权限时，私有主体和查无此人是同一个错误。已撤销授权在重新加载保存的世代后仍然无效。

跨域发现没有实现。名字不替换网络地址。这是 design-only。

## 已实现的 UEP

native-component。版本号是 1。操作名保留 DESCRIBE、DISCOVER、REQUEST、INVITE、ACCEPT、DECLINE、GRANT、REVOKE、EXECUTE、REPORT、VERIFY、TERMINATE。

客户机闭环实际发送的是 Request、Accept、Execute、Verify、Revoke。Discover、Invite、Decline、Grant、Report、Terminate 没有在客户机日志里单独跑过。传输用现有进程和 VFS，没有新的网络协议。

## Native V-ID

native-component。`VidService` 用公钥注册，挑战只可用一次，签名覆盖身份号、挑战、进程号和世代。另一个进程号不能使用会话。撤销钥匙会撤销会话。这不是内核身份服务，也没有接到每个 `test-not-vid` 容器的读写上。

`u_prisma` 会打印 `[vid] pop-ok`。那是 Prisma 程序里的 Ed25519 持有证明，和 Persona 的 `VidService` 不是同一个服务。容器适配器仍是 `test-not-vid`。

## Prisma 文件主体

native-live，同时是 test-only。闭环用 `KDF_TEST_ONLY` 和 `OpenPolicy::TEST` 做内存中的包，公共分区读出 `task-body`，外部主体读私人分区 `hidden-secret` 会失败。授权只给分区 1 的 Execute。这不是 KDF 2 部署容器，也不是另一个进程里的文件服务。

macOS 与 VOS 的 KDF 2 双向解锁在 `u_prisma` 和宿主 `prisma` 命令里，不属于文件主体。

## 四主体闭环的实际运行方式

native-live。`v_init` 不启动 `u_persona`。测试从 shell 执行 `app launch /bin/u_persona`。同一个进程登记四把钥匙、跑完闭环、把状态写到 `/data/persona.state`，然后打印 `[persona] loop-ok` 和 `[persona] OK`。冷重启后再读该文件，已撤销授权仍然无效，打印 `[persona] resume-ok`。它不是其他进程可以调用的 IPC 服务。

## 尚未实现

| 能力 | 标记 |
|---|---|
| 会议、V-Lens 参会 | design-only |
| 联邦发现、Bridge | design-only |
| V-Mail | design-only |
| VTX 预算和真实市场 | blocked，`live_market=0` |
| Autonomia、模型推理、执行不可信文件代码 | blocked |
| 为上述能力预留的可调用入口 | blocked，没有添加 |
| Phase 3 Coniunctio | blocked，等待下一阶段授权 |
| 生产放行 | blocked，`production_clearance=false` |

## 测试适配器与宿主依赖

- `test-not-vid` 是容器适配器，不是 V-ID。
- Persona 文件包使用测试 KDF 和 `OpenPolicy::TEST`。部署策略会拒绝这把测试 KDF。
- 客户机闭环不调用 macOS。MEMORIA 的宿主解锁使用 `~/Veltrix-Universalis/target/debug/prisma`。
- 构建客户机需要 `scripts/build.sh --features horizon`，目标是 `aarch64-unknown-none` 和 `aarch64-unknown-uefi`。

## 已知安全限制

- 本地审查不是外部认证。五项旧发现只对 `995a8af` 的那次复审关闭。
- 同时换掉容器和 `.auth`，或者两者都不存在时由内存中的句柄另写一对，不能当成硬件防回滚。
- Schedule 1 仍用原始主钥解签名种子。根钥泄露可以重新推导各个标签。
- 内存清零不覆盖编译器副本、交换分区和崩溃转储。
- 页表配额没有单独打满。两个进程真正并发的匿名映射没有做，shell 会等待前一个程序。
- 第二台物理机没有启动。
