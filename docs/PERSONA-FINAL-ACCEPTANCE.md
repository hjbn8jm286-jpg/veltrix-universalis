# Persona 0.0.2 开发侧收尾记录

这是原开发侧在 2026-12-07 记下的结果。它不是 VERITAS 的独立验收结论。VERITAS 需要按 `docs/VERITAS-HANDOFF.md` 自己构建或使用下面这份镜像重跑，不能只相信本文。

## 冻结点

| 项 | 值 |
|---|---|
| 宿主仓库 | `/Users/dangzihao/Veltrix-Universalis` |
| 宿主分支 | `universalis-0.0.1` |
| 镜像所依据的宿主提交 | `060a4c24c58b32f4b9c25c6a6f340b0d212c70e9` |
| 客户机仓库 | `/Users/dangzihao/Veltrix-Universalis/vos-guest` |
| 客户机分支 | `universalis-guest` |
| 镜像所依据的客户机提交 | `1aa7d5e825bae1edbb4911d8ba499d3fe4d53f4d` |
| 其后的测试脚本提交 | `9ee46c1cce782a1d7013b942907c3cf4b82b7b20` |
| rustc | `1.100.1 (20ddd0171 2026-11-25)` |
| cargo | `1.100.1 (3acc79c0c 2026-11-05)` |
| 构建 | `env -u CARGO_TARGET_DIR bash scripts/build.sh --features horizon` |
| 用户态目标 | `aarch64-unknown-none` |
| 内核目标 | `aarch64-unknown-uefi` |
| EFI SHA-256 | `4730b65954877b04448010508c0ff0c8ef4273d7662d15ecedd8e7263513b3f8` |
| bootfs SHA-256 | `9a03862035673aa5f904a3cb0574f44549c4ff5f1ab7a0575a43139a6df6a885` |

`9ee46c1` 只改了 `scripts/test_memoria.py`，让宿主在新建容器前删掉残留的 `.prsm` 和 `.auth`。它没有进入 EFI 或 bootfs。候选镜像是按 `1aa7d5e` 和宿主 `060a4c2` 构建后复制出来的。

候选文件：

- `vos-guest/reports/persona-final-20261207/BOOTAA64.EFI`
- `vos-guest/reports/persona-final-20261207/bootfs.img`

数据盘由各测试脚本新建。没有打开 Puritas 探测盘。构建日志在同一目录的 `build.log` 和 `build-meta.txt`。

## 本轮开发侧结果

| 检查 | 结果 | 日志 |
|---|---|---|
| `loop_checks` 4/4 | 通过 | `loop_checks.log` |
| `PERSONA_OK` | 通过。闭环后冷重启仍打印 `resume-ok` | `persona.log` |
| 未唤醒、无授权、休眠、预算 | 在宿主测试里拒绝。未唤醒和无授权不扣预算 | `loop_checks.log` |
| `MEMORIA_OK` | 通过。见 `MEMORIA-RECHECK.md` | `memoria.log` |
| 磁盘写满 | 通过。见 `DISK-FULL-RECOVERY.md` | `disk-full.log` |
| Horizon 32/32 | 通过 | `reports/horizon-e2e-20261207-200429.txt` |
| Olm 三轮 | 同一镜像上第一次第三轮发现失败；原脚本重跑后 `olm_recheck_fail=0` | `olm.log` 与 `olm-rerun.log` |

`PERSONA_OK` 只覆盖四主体闭环和重启后的撤销。设计差距见 `docs/PERSONA-DESIGN-GAP.md`。对抗用例见 `docs/PERSONA-ADVERSARIAL.md`。

## 仍然有效的限制

`production_clearance=false`。`live_market=0`。没有并入 `puritas-maintenance`。没有启动 Phase 3。没有改 MedCore。这次记录不代替外部认证，也不代替 VERITAS 自己的复测。
