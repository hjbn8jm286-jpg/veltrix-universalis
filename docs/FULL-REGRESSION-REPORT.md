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

这是 QEMU 里的块层中断，不是第二台物理机断电，也没有把磁盘写满。

## 仍然挡住的事项

- 没有 Native V-ID 实现。`test-not-vid` 不是身份服务。
- 九份 Notion 档案这次没有打开。
- 没有第二台机器复跑。
- 客户机写中断和同步后强制退出已经在独立测试盘上通过。真实磁盘写满和第二台物理机断电还没有做。
- 没有独立安全审计。
- `production_clearance=false`。`live_market=0`。
- Phase 2 没有开始。

Hub 时间点文件 `backup/SHARED-20261206-memoria.md` 的 SHA-256 仍是 `edc8842fcb6e1a0c53ea205ba0f7adce0be8056fd093321d6db01285fdb227cd`。没有覆盖正在使用的 Hub。

这轮可以申请把 `universalis-guest` 放进合流审查。合流本身没有执行。
