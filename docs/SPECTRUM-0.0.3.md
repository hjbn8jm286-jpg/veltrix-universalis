# SPECTRUM 0.0.3

专项：VELTRIX PRISMA — LUMEN SOVEREIGN 阶段 B  
线格式：容器版本 **1**（兼容 Genesis / CORPUS）  
库版本：`prisma-core` **0.0.3**

## 能力

1. **投影（Spectrum）**  
   `Container::project(subject)` 仅返回该主体具有 READ 的分区及对象明文。未授权分区直接省略，禁止“先下发全文再在界面隐藏”。

2. **盲写（Blind Write）**  
   `blind_append` 仅需 APPEND；不向调用方返回历史明文；写入后给出签名收据；重复提交（同主体/分区/对象/父修订/内容哈希）拒绝；APPEND 不能改名或获得 WRITE。

3. **编辑提案（Proposal）**  
   有 READ 可提出；批准前不改正式内容；过期基准 Revision 冲突；所有者可批准/拒绝/要求修改；提案路径不能自行提升 WRITE。

4. **ADMIN 与明文**  
   `normalize(ADMIN)` **不再**自动包含 READ。所有者创建时授予 `OWNER_RIGHTS`（含显式 READ）。

## 用户角色标签

`role_on`：仅查看 / 可补充 / 可编辑 / 可管理 / 禁止访问 / 自定义。

## 非目标

Autonomia、Persona 文件主体、Hub 生产迁移、svc_prisma、L3/L4、密文语义推理。
