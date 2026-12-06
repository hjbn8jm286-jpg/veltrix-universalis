# 宿主与客户机互操作

2026-12-06。虚拟磁盘是 `vos-guest/target/prisma-guest/data-prisma-guest.img`，不是 Puritas 探测盘。客户机程序在侧分支 `257df0a` 的 `/bin/u_prisma`。启动盘是这个工作区自己的，不是 Puritas 探测镜像。

| 方向 | 结果 |
|---|---|
| 客户机创建，重启后再读 | 通过。两次都打印 `[prisma] OK`。 |
| 客户机创建，macOS 读取 | 通过。没有 `--allow-test-kdf` 时命令失败；加上之后私有分区是 `private-fact`。 |
| macOS 用编号 1 创建，客户机读取 | 通过。客户机打印 `[prisma] host-test-ok`，内容是 `from-host`。 |
| macOS 用编号 2 创建，客户机处理 | 拒绝。打印 `[prisma] deploy-rejected`，没有用测试参数去派生。 |
| 无权限主体读私有分区 | 客户机内部检查返回拒绝，否则不会打印 OK。 |
| 损坏容器 | 宿主测试翻转中间字节后拒绝。客户机沿用同一校验。 |

规范化编码的小向量在 `vectors/`。两边都使用同一份 `prisma-core`。
