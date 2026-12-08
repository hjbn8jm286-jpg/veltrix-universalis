# CONVERGENTIA-STORAGE-DEPENDENCY

## Tracking

- REQ: **REQ-VOS-STORAGE-DURABILITY-001**  
- Related Hub: V-Mail NATIVITAS **#378** / **#388** (class of Native flush risk)  
- Prisma Hub TRANSITUS prior: **#392**

## Prisma Native needs (when unblocked)

| Artifact | Required guarantee |
|---|---|
| Container `.prsm` | Durable commit + ordered visibility |
| `.auth` witness | Durable after or with container per agreed protocol |
| `.hwm` | Durable; missing semantics honor `require_highwater` |
| CAS blocks | Durable before Manifest publish is acknowledged |
| Manifest | Only after referenced blocks durable |
| Parent directories | Durable dentry updates |
| Device flush | Explicit success/failure from VOS storage |

## Host vs Native

| | Host TRANSITUS | Native |
|---|---|---|
| Status | Limited `sync_all` path improved | **BLOCKED** until CONVERGENTIA delivers |
| Gap class | Multi-file windows remain | Device FLUSH / VFS commit (see #378 class) |

Do **not** reimplement VOS storage. Do **not** allocate system ABI from Prisma.
