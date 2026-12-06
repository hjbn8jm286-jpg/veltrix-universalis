# 已有功能清单

范围是 Puritas 候选镜像里的 EL0 程序。状态是 `native-component`，不是发行版。

## 桌面可打开的程序

- V-Shell、文件浏览、系统监视、系统设置：桌面内建。
- V-Mail：`/bin/u_vmail_gui`。公开邮件，HPKE。群组 MLS 仍是 `E_NOSYS`。
- VTX：`/bin/u_vtx_gui`。测试额度，`live_market=0`。
- AURUM：`/bin/u_aurum_gui`。一对一聊天、私人书信、记忆、解绑。
- V-Lens：`/bin/u_vlens_gui`。会议窗口。`camera_hw=0`。
- 包管理：`/bin/u_pkg_gui`。
- 安装器：`/bin/u_installer`。只处理虚拟盘。
- 联邦窗口：`/bin/u_fed_gui`，在壳命令里，不在十个图标里。

## 开机服务

`v_init` 拉起 kv、echo、vmail、vlens entity、federation、vtx、pkg、aurum、media，以及会自行崩溃并封顶重启的 `u_ext_crash`。这些是服务，不是应用。

## 没有算进本清单的东西

Congressus 未提交的更长 V-Lens、Mercatus 脏工作区自己的操作码布局、vodozemac-nostd、完整 iOS/Android/Windows SDK。它们没有并入这条镜像。
