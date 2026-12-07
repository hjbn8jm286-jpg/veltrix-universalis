# 本轮回归与合流门禁

2026-12-07。客户机 `de12e5e`，宿主文档在本提交。没有并入 `puritas-maintenance`。Puritas 头仍是 `3059e68`。没有改 MedCore，没有动 Puritas 探测盘。

## 门禁

| 条件 | 结果 |
|---|---|
| Horizon 32/32 | 通过。`horizon-e2e-20261207-131055.txt` |
| 三项 Olm 各三轮 | 通过。`olm_recheck_fail=0` |
| 内存安全 | 通过。见内存安全报告。页表配额没有单独打满 |
| KDF 2 双向解锁 | 通过。`MEMORIA_OK` |
| 系统调用 74、75 | 新编号，不与 Puritas、Sovereignty、Horizon-Continue 已有编号冲突 |
| 历史功能 | 端到端覆盖了 ELF 启动、IPC、Capability 路径上的服务、V-Mail、VTX、V-Lens、联邦、AURUM、安装包服务在位。串口运行没有重测桌面像素，也没有重跑安装器断电 |
| Puritas | 头提交未改，探测盘未打开 |
| 镜像与回滚 | 见下 |

## 镜像

修复后内核 EFI `b18e294264b1cab663ebce52e7f972c0b0bfd4db2e6a48e49fb330f154e15099`。

修复后 bootfs `cd013194221111055ae7ad571467d9a023058f071c2a5ca137961a46e8bd4501`。

回滚客户机到 `6bd6d94` 再构建，会回到修复前的时序窗口。那个内核 EFI 是 `45dd6be0a9b8d7ecf8dbfb7fc7a45fb60d3feb17aa1ee4ebecf7fb7348a9e11b`。不要重置 `puritas-maintenance`。

## 仍然挡住的事项

- 没有 Native V-ID 实现。`test-not-vid` 不是身份服务。
- 九份 Notion 档案这次没有打开。
- 没有第二台机器复跑。
- 没有在客户机上制造写到一半断电或真实磁盘写满。
- 没有独立安全审计。
- `production_clearance=false`。`live_market=0`。
- Phase 2 没有开始。

Hub 时间点文件 `backup/SHARED-20261206-memoria.md` 的 SHA-256 仍是 `edc8842fcb6e1a0c53ea205ba0f7adce0be8056fd093321d6db01285fdb227cd`。没有覆盖正在使用的 Hub。

这轮可以申请把 `universalis-guest` 放进合流审查。合流本身没有执行。
