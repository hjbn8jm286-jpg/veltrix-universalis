# AUTONOMIA 0.0.5

确定性授权引擎：`persona_core::autonomia::AutonomiaEngine`。

- 所有者 `OwnerDelegation` 设定分区/动作/期限天花板  
- 支持 Standing / Timed / Topic / Task / SingleUse / Conditional  
- 模型建议仅顾问；不能单独决定最终授权  
- 无法判定或越界 → Deny / NeedsOwner  
- 文件主体可撤临时权；披露明文不可追回（见 `disclosure_limits`）  
- **禁止**向临时参会者释放不受限永久分区密钥（非公开 Standing → NeedsOwner）
