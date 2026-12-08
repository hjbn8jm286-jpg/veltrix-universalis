# WIRE-V2-DRAFT

Branch: `prisma-maxima-aeternitas` · Ch.21–23  
Status: **research candidate — not a completed standard**

## Goals

Independent partition identity, data keys, access/edit policy, partition add/remove/version/integrity, dynamic auth, extensible partition count.

## Competitive sketches

| Scheme | Notes |
|---|---|
| Fixed five partitions | Simple; risks hard-coding |
| Extensible partition table | Preferred research direction |

## Required companions

v1 reader · v2 candidate reader · version reject · isolated v1→v2 migrate · safe v2→v1 export with loss report.

**Do not** announce Wire v2 as formal standard in this wave.
