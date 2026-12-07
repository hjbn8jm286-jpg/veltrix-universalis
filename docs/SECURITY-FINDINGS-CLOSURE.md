# 五项发现的关闭记录

复查对象是宿主 `995a8af`。结论来自独立复查，不是实现者自己宣布关闭。这不是外部认证机构的审计。

| 发现 | 根因 | 修复 | 证据 | 复查 | 剩余风险 |
|---|---|---|---|---|---|
| 未认证世代号 | 保存时直接读明文世代号 | 先核对 HMAC | `tampered_generation_is_not_written_over` | 关闭 | 知道口令的人仍可重写整个文件 |
| 旧备份带回授权 | `.bak` 是仍能通过校验的旧容器 | 读取和恢复都套用当前见证；见证还在时不能用旧内存覆盖 | `backup_restore_keeps_a_revocation` | 关闭 | 容器和见证一起被换成旧的一对时检测不到 |
| 签名种子用主密钥封装 | `seal_key` 原样返回根材料 | 编号 2 使用 `prisma-sign-wrap-v1`，`portable::create` 相同 | 容器含 `purpose-v1` | 关闭 | 根材料全部泄露后派生密钥仍能重算 |
| 敏感材料不清零 | `ed25519-dalek` 未启用 `zeroize` | 已启用；容器丢弃时清主密钥、分区密钥和正文 | 依赖与 `Drop` | 关闭 | 编译器复制、交换空间、崩溃转储 |
| 未显式授权就创建 TEST_ONLY | `create_kdf` 用了测试策略 | 默认拒绝 KDF 1，CLI 需要 `--allow-test-kdf` | `default_create_refuses_test_only_kdf` | 关闭 | 显式测试策略仍可创建测试容器 |
