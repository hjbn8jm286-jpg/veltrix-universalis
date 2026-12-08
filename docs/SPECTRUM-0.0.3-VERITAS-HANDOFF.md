# SPECTRUM 0.0.3 → VERITAS 交接

路径：`/Users/dangzihao/Veltrix-Prisma` 分支 `lumen-sovereign`  
本文不是验收通过声明。

## 复测

```sh
cd /Users/dangzihao/Veltrix-Prisma
cargo test -p prisma-core --offline
cargo test -p persona-core --offline
```

期望合计 33 项通过（开发侧）。

## 必读

- `docs/SPECTRUM-0.0.3.md`
- `docs/SPECTRUM-0.0.3-THREAT-MODEL.md`
- `docs/SPECTRUM-0.0.3-TEST-REPORT.md`
- `docs/LUMEN-SOVEREIGN-BASELINE.md`

## 不要验收为已实现

Autonomia、Persona 文件主体参会、Hub 生产迁移、svc_prisma、L3/L4、硬件防回滚。
