# CORPUS 0.0.2 → VERITAS 交接

开发侧提交：`e151e5a`  
路径：`/Users/dangzihao/Veltrix-Prisma` 分支 `lumen-sovereign`  
本文不是验收通过声明。

## 复测命令

```sh
cd /Users/dangzihao/Veltrix-Prisma
cargo test -p prisma-core --offline
cargo test -p persona-core --offline
```

期望：prisma-core 24 + persona-core 4 = 28 通过（以本机日志为准）。

## 必读

- `docs/LUMEN-SOVEREIGN-BASELINE.md`
- `docs/CORPUS-0.0.2-FORMAT.md`
- `docs/CORPUS-0.0.2-THREAT-MODEL.md`
- `docs/SECURITY-FINDINGS-CLOSURE.md`（五项关闭证据，对象历史 `995a8af`）
- `docs/CORPUS-0.0.2-KNOWN-LIMITATIONS.md`

## 不要验收为已实现

SPECTRUM 投影、Blind Write、Autonomia、文件主体参会、svc_prisma、第二台物理机、硬件防回滚、Hub 生产数据迁移。
