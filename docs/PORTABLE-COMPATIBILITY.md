# portable 兼容

新的 `portable::create` 和 `Container::create` 一样：

- 签名种子用 `prisma-sign-wrap-v1` 封装，正文标记 `sign_wrap=purpose-v1`、`key_schedule=2`。
- 同时产生授权见证。没有这份见证，`read_named` 拒绝编号 2 的容器。
- 分区密钥仍用 `prisma-wrap-v1`，容器 HMAC 仍用 `prisma-mac-v1`，数据密钥仍是随机的。

没有 `key_schedule` 的旧容器仍用主密钥解开签名种子。那种文件没有独立见证，不能靠它绕过新文件的撤销检查。本轮没有批量迁移已经存在的容器。
