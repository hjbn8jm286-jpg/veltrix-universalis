# 本轮安全改动范围

宿主测试 `prisma-core` 的 `custodia`、`vid`、`genesis` 和 `adversarial` 已通过。

已覆盖的对抗情形：

- 改动容器字节后，保存返回完整性错误，并且不会把文件写回。
- 用上一份备份覆盖当前文件后，已撤销的读者仍被拒绝，所有者仍能读到内容。
- 删掉 `.auth` 后，当前读取被拒绝。
- 默认创建拒绝 KDF 1。显式测试策略仍可创建测试容器。
- 持有证明绑在容器号上。另一份容器号的签名不能读取。
- 证明不能把只读变成可写。撤销后的同一签名被拒绝。
- 新容器的签名种子使用 `purpose-v1`，不再直接用 Argon2id 根材料当封装密钥。

客户机 `u_prisma` 在真实 QEMU 里打印了 `[vid] pop-ok`，并完成 KDF 2 双向解锁。同一镜像 Horizon 端到端 32/32，Olm 三项三轮通过，512 KiB 磁盘写满后旧包仍在。内核 EFI SHA-256 `24ef3a837bdf7e142f18ca55d96110f2470a86e6af2f9ca936b9f5bbb98a2884`。bootfs SHA-256 `5706bd4f917ae1b5fa903f90ee1499715b90581df5e599c3bbe00ff127ab6cd9`。这不是外部认证。

`ed25519-dalek` 已打开 `zeroize`。`VidKey` 和容器的主密钥、分区密钥、记录正文在丢弃时清自己的缓冲区。编译器复制、交换空间和崩溃转储不在这个保证里。

独立复查没有把五项全部关掉。未认证世代号、`Container` 的签名密钥分离、`zeroize` 特性和 TEST_ONLY 默认拒绝被认为已经挡住。备份授权仍有两条路：`save` 在内存世代和备份一致时可能重写 `.auth`，以及 `portable::read_named` 只看容器正文里的授权。复查之后又补了保存前对照 `.auth`，以及命令行按容器打开而不是只读正文。这两处补丁没有再次送审。`portable::create` 仍用旧的签名封装。同机同时替换容器和 `.auth` 仍然检测不到。`production_clearance` 仍是 false。
