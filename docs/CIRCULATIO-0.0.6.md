# CIRCULATIO 0.0.6

- 独立 CLI（无需 V-Lens/VHub）：`stage|roles|project|blind-append|propose|transfer-manifest`  
- `TransferManifest`：按块增量校验，保留 Object/Revision/Content Hash 与分区名  
- `local_open_requires_bridge() == false`  
- 目标平台列表 ≠ 第二台物理机实测；交叉编译成功 ≠ 运行成功  
