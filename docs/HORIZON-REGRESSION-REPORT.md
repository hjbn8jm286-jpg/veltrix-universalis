# Horizon 回归

2026-12-07。修复后的镜像是客户机 `de12e5e`。

`python3 scripts/test_horizon_e2e.py` 结果：`horizon_e2e_pass=32 horizon_e2e_fail=0`。

日志：`vos-guest/reports/horizon-e2e-20261207-131055.txt`。

冷启动 7576 毫秒。发现 1018 毫秒。Olm 发送加收取 2805 毫秒。三次热重启平均 7744 毫秒。线上没有测试明文，`wire_bytes=5733`。`live_market=0`。`production_clearance=false`。离线刷新是 `sealed_sent=1|sealed_pending=0`。

三项又用 `scripts/recheck_olm.py` 各跑三轮，每轮都是新磁盘、新虚拟机：

- 第 1 轮：聊天、回信、断线排队、冷启动解密，通过。
- 第 2 轮：通过。
- 第 3 轮：通过。

`olm_recheck_fail=0`。

内核 EFI SHA-256 `b18e294264b1cab663ebce52e7f972c0b0bfd4db2e6a48e49fb330f154e15099`。

bootfs SHA-256 `cd013194221111055ae7ad571467d9a023058f071c2a5ca137961a46e8bd4501`。

这次端到端走的是串口壳，启动日志写明没有 GOP 帧缓冲。原生桌面像素没有在这轮重新截图。
