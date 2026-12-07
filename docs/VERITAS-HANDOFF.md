# 交给 VERITAS 的复测材料

开发侧已经停在 Persona 0.0.2 的收尾。本文只提供路径、命令和已经跑过的日志。VERITAS 的结论要单独写，不能把本文或 `PERSONA_OK` 当成验收通过。

## 仓库

| 项 | 值 |
|---|---|
| 宿主 | `/Users/dangzihao/Veltrix-Universalis`，分支 `universalis-0.0.1` |
| 镜像所依据的宿主提交 | `060a4c24c58b32f4b9c25c6a6f340b0d212c70e9` |
| 客户机 | `/Users/dangzihao/Veltrix-Universalis/vos-guest`，分支 `universalis-guest` |
| 镜像所依据的客户机提交 | `1aa7d5e825bae1edbb4911d8ba499d3fe4d53f4d` |
| 客户机当前提交 | `9ee46c1cce782a1d7013b942907c3cf4b82b7b20` |

`git diff 1aa7d5e 9ee46c1` 只应看到 `scripts/test_memoria.py`。那次提交不在镜像里。

## 构建

在客户机仓库：

```sh
env -u CARGO_TARGET_DIR bash scripts/build.sh --features horizon
```

当时的工具链是 rustc 1.100.1 `(20ddd0171 2026-11-25)`，cargo 1.100.1 `(3acc79c0c 2026-11-05)`。用户态目标 `aarch64-unknown-none`，内核目标 `aarch64-unknown-uefi`。`scripts/build.sh` 默认 `CARGO_NET_OFFLINE=true`。

已经复制的候选镜像：

- `vos-guest/reports/persona-final-20261207/BOOTAA64.EFI`
- `vos-guest/reports/persona-final-20261207/bootfs.img`

EFI SHA-256 `4730b65954877b04448010508c0ff0c8ef4273d7662d15ecedd8e7263513b3f8`。bootfs SHA-256 `9a03862035673aa5f904a3cb0574f44549c4ff5f1ab7a0575a43139a6df6a885`。构建日志是同目录的 `build.log`。各测试脚本把 ESP 和 bootfs 复制到自己的临时目录再启动，数据盘从空文件建起。

宿主校验和是仓库根目录的 `SHA256SUMS`。它覆盖已跟踪的源码和文档，不覆盖客户机镜像。

## 独立复测

宿主拒绝用例：

```sh
cargo test -p persona-core --offline --test loop_checks
```

客户机，工作目录是 `vos-guest`。跑之前删掉脚本要独占创建的旧测试盘，不要删 Puritas 探测盘：

```sh
rm -f target/persona/data-persona.img
python3 scripts/test_persona.py

rm -f target/memoria/data-memoria.img
python3 scripts/test_memoria.py

(cd scripts && python3 -c "import test_pkg_transaction as t; t.test_sector_exhaustion()")

python3 scripts/test_horizon_e2e.py
python3 scripts/recheck_olm.py
```

`test_memoria.py` 调用 `~/Veltrix-Universalis/target/debug/prisma`。需要先在宿主仓库执行 `cargo build -p prisma-cli --offline`。QEMU 使用 `~/Veltrix-Native-tools/cellar/qemu/11.1.3/bin/qemu-system-aarch64`，virt、HVF、512 MiB。Persona 用 MAC `52:54:00:dd:00:41`。MEMORIA 用 `52:54:00:dd:00:31`。

## 本轮日志

目录 `vos-guest/reports/persona-final-20261207/`：

| 文件 | 内容 |
|---|---|
| `loop_checks.log` | 宿主 4 项通过 |
| `persona.log` | `PERSONA_OK` |
| `memoria.log` | `MEMORIA_OK` |
| `disk-full.log` | 512 KiB 卷升级被拒绝，旧包还在 |
| `horizon.log` | 指向 `horizon-e2e-20261207-200429.txt`，32/32 |
| `olm.log` | 第一次三轮里第三轮 `discover` 失败 |
| `olm-rerun.log` | 同一脚本、同一镜像重跑，`olm_recheck_fail=0` |
| `olm-pass/` | 重跑后三轮的原始会话 |
| `olm-first/` | 第一次前两轮的会话。第三轮在写报告前就返回了，没有会话文件 |

## 不要当成已经实现

见 `docs/PERSONA-DESIGN-GAP.md`。会议、联邦发现、V-Mail、VTX 市场、Autonomia 和 Phase 3 都没有做。`native-vid` 不是内核身份服务。`test-not-vid` 仍是容器适配器。Persona 文件包用的是测试 KDF。

磁盘写满测试没有另放一份包外用户文档。`u_memoria` 的 4 KiB、1 MiB、19 MiB 和重复释放由程序内部检查，日志只有 `[memoria] OK`。页表单独打满和两个进程同时匿名映射没有做。第二台物理机没有启动。

## 回滚

不要重置 `puritas-maintenance`，不要改 MedCore，不要打开 Puritas 探测盘。若要回到这轮收尾之前的源码，宿主是 `a41d71b`，客户机是 `c3e54ee`。那样会去掉预算检查顺序、客户机锁文件记录，以及 MEMORIA 清理残留见证的脚本。候选镜像就不会再对应该源码。

`production_clearance` 保持 false。`live_market` 保持 0。
