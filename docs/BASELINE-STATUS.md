# 基线状态

核验时间：2026-12-06 18:30 前后。只读，没有停止 Puritas 探测。

## 当前 Puritas

- 分支 `puritas-maintenance`，HEAD `f45f273`（只改了探测记录脚本）。
- 镜像字节提交仍是 `4b8509c`。
- EFI SHA-256 `299c7b38ce7038e492c1a07438f988de5cd09333ac27d4ee775150a0803d9e1f`。
- bootfs SHA-256 `d5ed42d21ab495511fd7e0e86d677ab6be2b6d6ef0afc77764e145f76d7d4fec`。
- `production_clearance=false`，`live_market=0`。

历史参考 `a8270bd` 的 233 次、14377 秒探测属于上一版镜像，不覆盖 `4b8509c`。

## 章程点名的六项

| 项 | 核验 |
|---|---|
| 扇区耗尽后重启 | `4b8509c` 已改提示符顺序。既有日志 `reports/puritas-txn-final.log` 以 `EXIT:0` 结束，并有扇区耗尽 PASS。本阶段没有重跑。 |
| MERCATUS 20–31 | `reports/puritas-mercatus.txt` 有 `dispatch=ok live_market=0`。17–19 没有改号。 |
| Bridge 真实回归 | 本轮没有重跑。先前记录是 22 端口关闭。 |
| Capability 计数 | 同一报告有 `caps=61 ipc_ep=14`。需要控制台权限。 |
| 网络连接计数 | 同一报告有 `sockets=1 waiters=0`。没有对端地址。 |
| 四小时最终验收 | 仍在运行。18:30 前后最新样本是第 161 次，`t=10048`，`alive=true`。没有 `result=PASS`。 |

## 工作区

同一仓库的 worktree：Genesis `5365c00`、Concordia `dc8ab3f`、Horizon-Continue `12237cc`、Horizon/Congressus 分支 `a004ec6`、Sovereignty `0780fc4`、Puritas `f45f273`。本阶段没有提交、重置或清理它们。Puritas 工作区只有未跟踪的 `reports/puritas-soak-final.txt`，那是正在写的探测记录。

## 阻塞

四小时探测未完成，Bridge 未重跑。因此 Prisma 停在独立仓库，不接入 VOS 主线，也不重编正在被探测占用的镜像。
