# MeetingService 实跑验收（开发侧）

日期：2026-12-08  
服务：本机 ClassroomLens MeetingService `http://127.0.0.1:7888`  
适配：`tools/lumen-congress`（LUMEN tip `persona-core`/`prisma-core`）  
编排：`scripts/real_integration.py`

## 运行时归因（禁止混淆）

| 层 | 使用情况 |
|---|---|
| 真实 MeetingService | **是** — health/create/invite/join/chat/state/leave/end |
| Host Runtime（persona-core） | **是** — 实体唤醒、授权、Provide、散会撤权、休眠 |
| Host Prisma（prisma-core portable） | **是** — 三分区对象；TEST_ONLY KDF + OpenPolicy::TEST |
| Native EL0 / CONVERGENTIA `veltrix.persona` | **否** — 本轮未跑 guest SHM 全环 |
| 测试身份 | **是** — 确定性 VidKey seed；容器主体 `owner`/`outsider`；非生产 V-ID |

**不得**将本报告写成 CONVERGENTIA Native 全环通过。

## 文件主体参会检查表

| # | 要求 | 结果 | 证据要点 | 实现层 |
|---|---|---|---|---|
| 1 | 独立主体身份 | PASS | `Kind::PrismaFile` 注册；join 名 `LumenPrismaFileSubject`；独立 session | Host + Meeting |
| 2 | 会议邀请 | PASS | `POST /v1/invite` → code；MeetingFileGate Registered→Invited | Meeting + Gate |
| 3 | 身份及授权验证 | PASS | Vid prove/session；Gate authenticate/authorize；Autonomia SingleUse | Host |
| 4 | 主体唤醒 | PASS | `STEP\|05_wake\|PASS` | Host |
| 5 | 真实议题请求 | PASS | contract Request/Accept；token 绑定 meeting_token | Host（议题字节） |
| 6 | 指定分区读取 | PASS | Provide `public/pilot.txt`；private outsider DENY | Host Prisma |
| 7 | 不同主体信息投影 | PASS* | portable 主体差异 + sovereign_pilot guest/dev/auditor 视界；Meeting 聊天仅公开证据哈希 | Host（*会议内未做多角色 project API） |
| 8 | 动态权限调整 | PASS | Autonomia grant → revoke_issued | Host |
| 9 | 越权拒绝 | PASS | private outsider；wrong_code 403；standing-private DENY；post_leave 401；replay 403 | Host + Meeting |
| 10 | 签名应答 | PARTIAL | Vid Ed25519 prove；证据为内容 SHA-256 回执；**非**完整会议级签章协议 | Host |
| 11 | 退出及撤权 | PASS | leave/end；Gate Exited；runtime grant revoke | Meeting + Host |
| 12 | 休眠及状态恢复 | PARTIAL | `sleep_all` PASS；**无**跨进程持久会话恢复实测 | Host |

## 原始日志位置

- 冻结提交复测：`reports/final-regress-20261208-164912/real-integration.txt`（`lumen_tip=57c5aa9`）
- `reports/real-integration.txt`
- Hub pilot：`~/Veltrix-Workspace/projects/prisma-lumen-pilot/evidence/real-integration/`
- 复跑：`python3 scripts/real_integration.py`（需 MeetingService 在线；结果归当前 HEAD）

## 对抗摘要

| 项 | HTTP/结果 |
|---|---|
| 伪造邀请码 | DENY 403 |
| 会后旧 token 读聊天 | DENY 401 |
| 结束后重放 join | DENY 403 |
| private 明文进会议聊天 | DENY（不出现） |
| 错误口令打开 | DENY |
| Standing + private | Autonomia DENY `partition-outside-ceiling` |
