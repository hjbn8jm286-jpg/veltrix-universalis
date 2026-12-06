# Hub 备份恢复演练

章程里给出的哈希 `1372675348d151b0c98c3ffef3f188113a3ff000be1edca9291003619dfdb931` 对不上现在的 Hub 文件。演练当时的文件哈希是 `2d823c07c5cd618b3c000dbbe7967c30789f1c3cdd86c3dbed18745365b08683`。MEMORIA 开始前的时间点副本是 `backup/SHARED-20261206-memoria.md`，SHA-256 `edc8842fcb6e1a0c53ea205ba0f7adce0be8056fd093321d6db01285fdb227cd`。它被复制到 `/tmp/memoria-restore/SHARED.md` 并通过 `cmp`。正在使用的 Hub 文件没有被这个副本覆盖。之后如果再追加交接文字，活文件的哈希会变，这不表示那份时间点副本失效。

演练没有替换正在使用的 Hub 文件。步骤是：

1. 备份副本在 `~/Veltrix-Universalis/backup/SHARED.md`，与当前 Hub 文件哈希一致。
2. 把备份复制到 `/tmp/hub-restore-drill/restored.md`，`cmp` 通过。
3. 另一份副本被追加了 `CORRUPT`，它和恢复副本不同。

这证明备份可以复制回来。它没有把损坏的正式 Hub 文件换掉，也没有把 Prisma 容器写成 Hub 的新存储。非敏感样本仍是 `pilot/engineering-note.md`，可以导入编号 1 或编号 2 的容器，再按字节导出。
