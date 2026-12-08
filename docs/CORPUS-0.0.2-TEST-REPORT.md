# CORPUS 0.0.2 开发侧测试报告

时间：2026-12-08  
主机：macOS darwin 25.6.0  
工作区：`/Users/dangzihao/Veltrix-Prisma` @ `lumen-sovereign`  
命令：`cargo test -p prisma-core --offline`；`cargo test -p persona-core --offline`

## 结果

| 套件 | 通过 |
|---|---|
| prisma-core unit (pbe) | 3 |
| adversarial | 5 |
| corpus（本阶段新增） | 5 |
| custodia | 6 |
| genesis | 3 |
| vid | 2 |
| persona-core loop_checks | 4 |
| **合计** | **28** |

失败：0。本报告是开发侧记录，**不是** VERITAS 独立验收。

## 兼容

- Genesis 既有用例全部通过（线格式 v1 未破坏）。
- 五项 Custodia 关闭用例仍通过。

## 性能（非正式基准）

- Chunk manifest 12 000 字节 / 4 KiB 块：单元测试内完成拆分、编码、组装与随机读。
- 未宣称优于 ZIP/CBOR/MessagePack；Genesis 对照数据仍见历史 `PRISMA-IMPLEMENTATION-SPEC.md`。
