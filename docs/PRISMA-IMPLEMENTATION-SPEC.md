# Prisma Genesis 0.0.1 实现说明

独立 crate：`prisma-core`。命令：`prisma`。身份适配器固定为 `test-not-vid`，不是 Native V-ID。

## PBE 版本 1

小端。类型标签：0 Null，1 Bool，2 有符号（zigzag 后最短 ULEB128），3 无符号 ULEB128，4 UTF-8 文本，5 字节，6 数组，7 文本键 map，8 16 字节引用，9 毫秒时间戳（int64 小端）。

Map 键按原始 UTF-8 字节严格递增。重复键、乱序、非最短整数、非法 UTF-8、未知标签、尾随字节都拒绝。嵌套不超过 32 层，单个值不超过 16 MiB，集合不超过 100000 项。没有浮点数。

相同逻辑对象、不同插入顺序，编码字节相同。随机密文不要求相同。

## 容器

魔数 `PRSM`，版本 `u16 = 1`。随后是 16 字节盐、正文长度、PBE 正文、64 字节 Ed25519 签名、32 字节 HMAC。

正文里有代数、授权、三个分区和被包装的签名种子。`public` 载荷是明文。`private` 与 `restricted` 各用自己的数据密钥做 XChaCha20-Poly1305，密钥再由主密钥包装。关联数据含分区名和代数，所以不能把一个分区的密文挪到另一个分区。

创建时就有这三个分区。`prisma partition --class sovereign` 或 `sealed` 返回不支持。

对象有 16 字节长期 ID、SHA-256 内容哈希、由 ID、父修订、哈希和序号算出的修订 ID。`import` 分配新 ID，这是独立副本。`append` 和 `update` 保留 ID 并记下父修订。`update` 可以改名，需要 WRITE。APPEND 不能改名，也不能新建对象。READ 不能写。缺省拒绝。ADMIN 含全部权利。GRANT 只能转授自己已经有的权利。

写入先写临时文件并 `sync`，再把旧文件换成 `.bak`，最后改名。代数不一致时返回冲突，不覆盖新文件。

原始文件按字节保存和导出。容器不会执行这些字节。

## 命令

`create` `inspect` `verify` `import` `export` `partition` `grant` `read` `append` `update` `recover`。

`inspect` 不需要口令，只列出公开名字，并标明完整性未校验。`verify`、读写和恢复需要口令。

## 对照

同一个小对象的编码长度：PBE 25 字节，JSON 35，CBOR 22，MessagePack 22，ZIP 160。PBE 比 JSON 和这个 ZIP 小，比 CBOR 和 MessagePack 大。1000 次纯编码往返约 3826 微秒。这不是加密容器的性能，也不说明 Prisma 全面更好。

## 验收门禁

| 门禁 | 结果 |
|---|---|
| 1–4 二进制、确定性、对象身份 | 宿主测试通过。跨平台向量只在这台 Mac 上生成，没有第二台机器复跑。 |
| 5–9 分区、越权、追加、完整性 | 通过。 |
| 10 原始字节恢复 | CLI `cmp` 通过。 |
| 11 中断恢复 | 校验损坏后从 `.bak` 恢复通过。真实断电没有做。 |
| 12–13 恶意输入和限额 | 编码测试加 200 组畸形输入，要求不崩溃。 |
| 14 CLI | 有。 |
| 15 Native VOS | 单独镜像里的 `/bin/u_prisma` 已在 QEMU 创建容器、拒绝无权限读取，并在重启后再次读出。宿主打开客户机写出的文件，私有分区逐字节一致。没有并入正在探测的 Puritas 镜像。 |
| 16 Hub 试点 | 只封装了 `pilot/engineering-note.md` 这一份自写样本。没有迁移 Hub。 |
| 17 历史系统回归 | 未跑。避免碰正在使用的镜像。 |
| 18 备份恢复 | Hub 文件副本哈希一致。容器恢复见上。 |
