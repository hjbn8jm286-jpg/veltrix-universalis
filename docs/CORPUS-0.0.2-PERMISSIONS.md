# CORPUS 0.0.2 权限模型（与现有 SDK 协调）

## 底层位

| 位 | 常量 | 语义 |
|---|---|---|
| 1 | READ | 读取授权分区对象 |
| 2 | APPEND | 追加/替换载荷但不可改名、不可新建（Genesis 行为保留） |
| 4 | WRITE | 写入/更新；Genesis 下新建仍检查 WRITE |
| 8 | GRANT | 转授自己已有的非 ADMIN 权利 |
| 16 | ADMIN | 规范化后含全部可委托位 |
| 32 | CREATE | 规范预留：新建对象（本阶段新建仍走 WRITE，避免破坏旧授权） |
| 64 | DELETE | 规范预留：删除/墓碑 |
| 128 | REVOKE | 规范预留：撤权能力位（现有 `revoke` API 仍要求 GRANT） |

导出与再分享：独立受控行为，本阶段无单独位；明文导出须由上层告知保护可能失效。

## 用户角色（呈现层）

| 角色 | 建议映射 |
|---|---|
| 仅查看 | READ |
| 可补充 | READ \| APPEND |
| 可编辑 | READ \| APPEND \| WRITE |
| 可管理 | ADMIN（或 GRANT+REVOKE 等显式组合） |

## 不变量

- READ ⊈ WRITE；WRITE ⊈ ADMIN 自动越权到其他分区  
- SPECTRUM 0.0.3：`ADMIN` 规范化**不再**自动包含 READ；所有者使用 `OWNER_RIGHTS`  
- 身份认证 ≠ 数据访问授权；`test-not-vid` 不是 Native V-ID
