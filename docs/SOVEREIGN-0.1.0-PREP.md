# SOVEREIGN 0.1.0 准备（未宣称完成）

本轮交付：

- `meeting_file::MeetingFileGate` 最小状态机：注册→邀请→认证→授权→活跃→退出  
- **已**做隔离真实对接：`scripts/real_integration.py` + `tools/lumen-congress` ↔ 本机 MeetingService `:7888`（见 `docs/REAL-INTEGRATION.md`）  
- **已**创建隔离 Hub 试点 `~/Veltrix-Workspace/projects/prisma-lumen-pilot/Project.prisma`（非生产）  
- **未**创建生产 Hub `Project.prisma`，**未**迁移私人记忆  
- CONVERGENTIA `svc_prisma` 仍属系统侧，本仓不重复实现  

正式 SOVEREIGN 验收仍需：VERITAS 独立结论；生产 Hub 迁移不在本轮。
