# 本轮回归与合流门禁

2026-12-07。Persona 0.0.2 收尾用的候选镜像，EFI `4730b65954877b04448010508c0ff0c8ef4273d7662d15ecedd8e7263513b3f8`，bootfs `9a03862035673aa5f904a3cb0574f44549c4ff5f1ab7a0575a43139a6df6a885`。它由宿主 `060a4c24c58b32f4b9c25c6a6f340b0d212c70e9` 和客户机 `1aa7d5e825bae1edbb4911d8ba499d3fe4d53f4d` 构建。同一张镜像上：`loop_checks` 4/4，`PERSONA_OK`，`MEMORIA_OK`，512 KiB 写满后旧包仍在，Horizon 32/32（`horizon-e2e-20261207-200429.txt`）。Olm 第一次第三轮发现失败，原脚本重跑后 `olm_recheck_fail=0`。这是开发侧记录，不是 VERITAS 的结论。没有新增系统调用，没有并入 `puritas-maintenance`，Phase 3 没有开始。细节见 `PERSONA-FINAL-ACCEPTANCE.md`、`MEMORIA-RECHECK.md`、`DISK-FULL-RECOVERY.md` 和 `VERITAS-HANDOFF.md`。

2026-12-07。Persona 0.0.2 在独立环境里跑通四主体闭环。客户机增加 `u_persona` 之后，Horizon 仍是 32/32，Olm 三轮 `olm_recheck_fail=0`，`MEMORIA_OK`，磁盘写满通过，`PERSONA_OK`。当时的内核 EFI `4b90dc93daab2d77a3afd201d2fdfa7a566d04c10309186390a743868ea692dd`。bootfs `cbda96cee19c921d6c87ac28f8cd79d582277e19dff6ef11b5d81a6da64d8ae3`。没有新增系统调用，没有并入 `puritas-maintenance`。

2026-12-07。安全收敛后的宿主是 `995a8af`，客户机是 `3622355`。没有并入 `puritas-maintenance`。Puritas 头仍是 `3059e68`。没有改 MedCore，没有动 Puritas 探测盘。

收敛镜像上的回归：Horizon 32/32，Olm 三轮 `olm_recheck_fail=0`，`MEMORIA_OK`（含 `[vid] pop-ok` 和 KDF 2 双向解锁），512 KiB 写满后旧包仍在。内核 EFI `9348fe62c71e3ab162629e56f8e79ab50296d4756c5d40b71069664e8cbd5634`。bootfs `41e8c3ce62778a4222c952e90c30b046ec8be9e8caaaac9385dd01fa92725cd8`。宿主随后只收紧了见证检查，没有改客户机镜像。

## 门禁

| 条件 | 结果 |
|---|---|
| Horizon 32/32 | 通过。`horizon-e2e-20261207-131055.txt` |
| 三项 Olm 各三轮 | 通过。`olm_recheck_fail=0` |
| 内存安全 | 通过。见内存安全报告。页表配额没有单独打满 |
| KDF 2 双向解锁 | 通过。`MEMORIA_OK` |
| 系统调用 74、75 | 新编号，不与 Puritas、Sovereignty、Horizon-Continue 已有编号冲突 |
| 历史功能 | 端到端覆盖 ELF、IPC、服务、V-Mail、VTX、V-Lens、联邦和 AURUM。桌面、安装恢复和写中断又在同一镜像上通过，见下 |
| Puritas | 头提交未改，探测盘未打开 |
| 镜像与回滚 | 见下 |

## 镜像

修复后内核 EFI `b18e294264b1cab663ebce52e7f972c0b0bfd4db2e6a48e49fb330f154e15099`。

修复后 bootfs `cd013194221111055ae7ad571467d9a023058f071c2a5ca137961a46e8bd4501`。

回滚客户机到 `6bd6d94` 再构建，会回到修复前的时序窗口。那个内核 EFI 是 `45dd6be0a9b8d7ecf8dbfb7fc7a45fb60d3feb17aa1ee4ebecf7fb7348a9e11b`。不要重置 `puritas-maintenance`。

## 补跑

同一 EFI 和 bootfs 上又跑了三项，磁盘都是测试脚本自己建的。

- 原生桌面：1280x720 和 1920x1080 帧尺寸与请求一致，画面有内容。不存在的 9999x9999 退回 1024x768。记录在 `vos-guest/reports/memoria-display-20261207/verified.json`。
- 安装：篡改包被拒绝。签名包安装、升级、回滚后应用数据还在，热重启后仍是 v=1、runs=4。`ALL PHASE 3 TESTS PASSED`。
- 存储中断：同步后杀掉虚拟机，冷启动仍读到原文件。一次写在块层确认前被截断。备份校验失败会被拒绝，恢复不能覆盖已有镜像。`pass=True`，三轮启动。记录在 `vos-guest/reports/horizon-powerloss-ttvyxq1v/result.json`。

这是 QEMU 里的块层中断，不是第二台物理机断电。

## 磁盘写满

2026-12-07 在客户机 `de12e5e` 上跑了既有的扇区耗尽测试。磁盘是临时目录里新建的 512 KiB 卷，不是 Puritas 探测盘。先装入一个小的已签名包，再复制文件把空闲空间压到 153600 字节。此时仍有 103 个空闲 inode，所以失败不是 inode 用完。随后拉取带 192 KiB 资源的升级包，客户机返回 `REJECTED err=-13`。旧的可执行文件和资源在重启后还在。

## 设计对照

对照来自 Kimi 同步进共享记忆的 Prisma 档案正文，记录 `8b5ed8d4d1b95268`，正文 SHA-256 `86e1062c29ab4b8c7e6ac8671e38ae3d863ab7af5cd1387683bc1be2347bbc2a`。这次没有再打开 Notion 链接。档案自己写明它不是已发布规范，也不是对仓库的独立验收。

已对齐的部分：独立 Rust 核心、分区独立数据密钥、Argon2id、XChaCha20-Poly1305、Ed25519、SHA-256、默认拒绝、原子更新、损坏后保留上一代。L3 和 L4 仍返回不支持。写下这一段时，Persona、Autonomia 和可组合云盘都还没有启动。Persona 0.0.2 之后的差距见 `docs/PERSONA-DESIGN-GAP.md` 和 `docs/PERSONA-ADVERSARIAL.md`。`test-not-vid` 没有被当成 V-ID。

档案里的类型码表还包含浮点和十进制，并且编号与现在冻结的 PBE 不同。那张表在档案里标的是候选，不是定稿。实现用的是已经冻结的较小类型集，魔数是 `PRSM`，扩展名是 `.prsm`。档案里的候选魔数当时还没定。CREATE、DELETE、APPROVE 这几项权限没有做。多媒体封装、盲写和文件投影也没有做。

档案末尾记下的 Horizon 29/32 是当时的交接快照。当前客户机结果以 `de12e5e` 的 32/32 为准。

## 仍然挡住的事项

- `native-vid` 只验证 Ed25519 持有证明。内核身份接口仍是 `sysinfo`。`test-not-vid` 仍是容器适配器。
- 九个原始链接没有再打开。Prisma 档案用的是已经同步进共享记忆的正文。
- Fedora `10.211.55.7`、Ubuntu `192.168.64.3` 和 `10.211.55.5` 的 22 端口本次探测仍关闭。没有启动虚拟机。
- 本地独立审查见 `docs/SECURITY-REVIEW.md`。它没有放行生产，也不是外部认证机构的审计。
- `production_clearance=false`。`live_market=0`。
- Phase 2 的 Persona 0.0.2 已在独立树里。Phase 3 没有开始。会议、跨域发现、V-Mail 和 VTX 预算没有做成可调用入口。

这次没有找到 `backup/SHARED-20261206-memoria.md`，也没有新建或覆盖它。先前记下的 SHA-256 是 `edc8842fcb6e1a0c53ea205ba0f7adce0be8056fd093321d6db01285fdb227cd`。没有覆盖正在使用的 Hub。

这轮可以申请把 `universalis-guest` 放进合流审查。合流本身没有执行。
