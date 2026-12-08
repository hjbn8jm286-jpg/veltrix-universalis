# CORPUS 0.0.2 已知限制

- 线格式仍为版本 1；产品版本 0.0.2 不写入文件头。
- `.prisma` 后缀仍不可打开。
- 分块数据内联于 manifest；单对象仍受 16 MiB PBE 上限；无外置块存储、无压缩、无跨域去重。
- CREATE/DELETE/REVOKE 位已规范；新建仍主要检查 WRITE（兼容 Genesis 授权）。
- ADMIN 规范化后仍含本分区 READ；“管理≠明文”留给 SPECTRUM。
- `test-not-vid` 仍是容器适配器；不重复实现 UNIVERSALIS V-ID 服务。
- 无硬件防回滚；容器与 `.auth` 同时回滚可能无法检测。
- 未跑第二台物理机；未迁移 Hub 生产数据；未实现 svc_prisma。
- 磁盘紧张（约 12 GiB 可用）；本工作区不复制 QEMU 镜像。
- `production_clearance=false`，`live_market=0`。
