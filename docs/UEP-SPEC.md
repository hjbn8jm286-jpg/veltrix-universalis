# 统一主体协议

版本号是 1。消息有编号、发送方、接收方、操作、载荷、授权世代、会话和有效世代。

操作名是 DESCRIBE、DISCOVER、REQUEST、INVITE、ACCEPT、DECLINE、GRANT、REVOKE、EXECUTE、REPORT、VERIFY、TERMINATE。

过期世代、未知版本和重复编号会拒绝或返回已有证据。传输仍用现有进程和 VFS，没有新的网络协议。
