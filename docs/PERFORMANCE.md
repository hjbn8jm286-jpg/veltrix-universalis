# 性能对照

小对象只比较裸 PBE，不含加密和文件头。数字来自 `encoding_size_against_common_containers`。

| 格式 | 字节 |
|---|---|
| PBE | 25 |
| JSON | 35 |
| CBOR | 22 |
| MessagePack | 22 |
| ZIP（内有一份 JSON） | 160 |

1000 次 PBE 编解码大约 3826 微秒。PBE 比 JSON 和这个 ZIP 小，比 CBOR 和 MessagePack 大。

完整容器还要加上盐、签名、HMAC 和分区包装。编号 1 的三分区小容器大约 1445 字节。编号 2 的一次创建和打开包含 19 MiB 的 Argon2id，在这台 Mac 上的对抗测试里作为其中一项，整组 5 个测试约 7.7 秒，不能把这 7.7 秒都算成编码时间。

没有用真实图片、音频或视频文件做对照。用随机字节冒充媒体文件不会得到有意义的压缩比较，所以没有做。
