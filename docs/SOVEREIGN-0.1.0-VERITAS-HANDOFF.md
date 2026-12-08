# SOVEREIGN 0.1.0 → VERITAS

开发侧候选，不是验收通过。

```sh
cd /Users/dangzihao/Veltrix-Prisma
cargo test -p persona-core --offline --test sovereign_pilot
cargo test -p persona-core --offline
cargo test -p prisma-core --offline
bash scripts/sovereign_pilot.sh
```

必读：`docs/SOVEREIGN-0.1.0.md`。  
禁止把开发侧 `SOVEREIGN_PILOT_OK` 写成生产放行。
