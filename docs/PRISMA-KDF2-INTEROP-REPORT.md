# Prisma KDF 2 互操作

2026-12-07。在 `de12e5e` 的镜像上重跑 `scripts/test_memoria.py`，磁盘是 `target/memoria`，不是 Puritas 探测盘。结果 `MEMORIA_OK`。

保留的行为：

- 编号 2 仍是 Argon2id，19 MiB，2 次迭代。客户机派生、解锁和重启后再解锁都打印 `[prisma] kdf2-ok`。
- 没有自动改用编号 1。
- 错误口令被宿主拒绝。
- 中间字节被改过的容器，宿主 `verify` 打印 `prisma: integrity check failed`。
- 宿主用默认策略读出客户机私有对象，长度 11，内容是 `kdf2-secret`。
- 宿主创建编号 2 容器后，客户机打印 `[prisma] host-kdf2-ok`。
- 进程退出后空闲页仍是 510988 KiB。

编号 2 仍然只是部署候选，不是独立安全审计。`test-not-vid` 没有被改成身份服务。
