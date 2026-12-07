# MEMORIA 在最终候选镜像上的复测

日期：2026-12-07。镜像 EFI `4730b65954877b04448010508c0ff0c8ef4273d7662d15ecedd8e7263513b3f8`，bootfs `9a03862035673aa5f904a3cb0574f44549c4ff5f1ab7a0575a43139a6df6a885`。脚本是 `vos-guest/scripts/test_memoria.py`。数据盘是脚本新建的 `target/memoria/data-memoria.img`，不是 Puritas 探测盘。原始日志是 `vos-guest/reports/persona-final-20261207/memoria.log`。日志末尾是 `MEMORIA_OK`。

第一次调用停在宿主 `prisma create`。工作目录里还留着上一轮的 `host-kdf2.prsm.auth`，见证仍在时不能另写一对容器。客户机侧当时已经打印过 `[memoria] OK`、`faulted=1`、`[vid] pop-ok` 和 `[prisma] kdf2-ok`。随后只改了测试脚本，删掉残留的容器和见证再重建宿主容器。没有改内核，也没有重新构建镜像。下面是这次完整跑通的结果。

| 检查 | 日志里的证据 |
|---|---|
| 4 KiB、1 MiB、19 MiB 和释放 | `u_memoria` 打印 `[memoria] OK`，进程退出码 0。程序本身检查这些长度；本日志没有逐项拆开打印 |
| 再次启动 | 第二个 `u_memoria` 同样 `[memoria] OK` |
| 非法地址 | `u_memoria_stale` 和 `u_memoria_foreign` 都在 `0x10000000` 故障，`faulted=1`，输出里没有 `BREACH` |
| 进程退出后回收 | 测试前和两个故障进程之后，`free=510988 KiB` |
| 重复释放 | 由 `u_memoria` 内部检查。日志只有总的 `[memoria] OK`，没有单独一行 |
| Native KDF 2 | 创建和重启后都有 `[prisma] kdf2-ok` |
| 身份持有证明 | `[vid] pop-ok` |
| 错误口令 | 宿主 `read-name` 返回 `permission denied` |
| 篡改 | 宿主 `verify` 返回 `integrity check failed` |
| macOS 打开客户机容器 | 读出 `kdf2-secret` |
| 客户机打开 macOS 容器 | `[prisma] host-kdf2-ok` |

页表配额没有单独打满。两个进程同时做匿名映射没有做，shell 会等前一个程序结束。
