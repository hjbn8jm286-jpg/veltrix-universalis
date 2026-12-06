# Native V-ID

SDK 目录把名为 V-ID 的条目标成 Native，服务名是 `kernel:sysinfo`，说明文字是进程号、服务身份和 Ed25519 设备探测。这不是 Prisma 可以调用的登录或凭证服务。

AURUM 的 `svc_aurum` 有自己的 V-ID 和密钥，范围在 AURUM 服务内部。VTX 护照结构里有身份字段，但不是给 Prisma 容器解锁用的认证接口。

本轮没有发现可以安全接入的 Native V-ID 认证服务。Prisma 继续使用 `test-not-vid`。普通名字只出现在权限表里，不用作密钥。没有伪造 V-ID，也没有重写 V-ID。
