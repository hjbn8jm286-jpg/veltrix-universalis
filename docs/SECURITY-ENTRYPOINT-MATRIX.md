# 安全入口矩阵

同一授权状态下，这些入口使用同一套拒绝规则。编号 2 的容器没有有效见证时，读取和保存都拒绝。

| 入口 | 实现 | 见证 | 撤销 |
|---|---|---|---|
| create | `Container::create`、`portable::create` | 写出第一代见证 | 尚无撤销 |
| open | `Container::open` | 缺少或损坏则后续操作拒绝 | 合并见证中的撤销 |
| read / read_named | `Container::read`、`Container::read_named`、`portable::read_named` | 编号 2 必须提供见证 | 已撤销主体拒绝 |
| save / append / update / import | `Container` | 见证缺失、损坏或更新时拒绝覆盖 | 不把旧授权写回去 |
| grant / revoke | `Container` | 同上 | 撤销写入容器和见证 |
| recover | `recover_policy` | 见证无法核对则拒绝恢复 | 不恢复已撤销权限 |
| export | CLI 经 `Container::read` | 与 read 相同 | 与 read 相同 |
| CLI read-name | `Container::open_policy` 后 `read_named` | 不走无见证的字节读取 | 与 read 相同 |

客户机 `u_prisma` 写出容器和 `.auth`，读取时把见证交给 `portable::read_named`。宿主命令行打开容器文件，因此能看到旁边的见证。
