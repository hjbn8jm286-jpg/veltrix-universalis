# Native V-ID 现状

没有实施新的身份服务。

现有材料里，SDK 把 V-ID 标成 `kernel:sysinfo`，内容是进程号和服务探测。AURUM 的身份和密钥留在 `svc_aurum`。VTX 护照有身份字段，但没有给 Prisma 解锁用的持有证明接口。

要接上 Prisma，至少还缺：公钥身份、持有证明、操作授权、密钥存放位置，以及撤销之后旧证明不能再授权。这些没有在本轮写成代码。`test-not-vid` 仍只是测试适配器的名字。
