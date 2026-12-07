# 磁盘写满恢复

日期：2026-12-07。使用的内核和 bootfs 与 Persona 最终候选镜像相同：EFI `4730b65954877b04448010508c0ff0c8ef4273d7662d15ecedd8e7263513b3f8`，bootfs `9a03862035673aa5f904a3cb0574f44549c4ff5f1ab7a0575a43139a6df6a885`。

脚本是 `vos-guest/scripts/test_pkg_transaction.py` 里的 `test_sector_exhaustion`。它在临时目录新建 512 KiB 的 VFSW 卷，不是 Puritas 探测盘，也不是日常使用的数据盘。原始日志是 `vos-guest/reports/persona-final-20261207/disk-full.log`。

先安装 `space_demo` v1。复制文件把空闲空间压到 153600 字节，当时仍有 103 个空闲 inode。再拉取带 192 KiB 资源的 v2，客户机返回 `REJECTED err=-13`。拒绝之后和冷重启之后，登记项、可执行文件和 v1 资源都与原来的包一致，没有留下 `apps/.vpk_txn`。`pkg run space_demo` 仍打印 `[sdk_horizon_demo]`。测试自行结束，没有停在等待或重启超时。

这次函数没有另写一份与包无关的用户文档。包内的旧可执行文件和旧资源还在。独立用户文档这一项没有在这次函数里取证。
