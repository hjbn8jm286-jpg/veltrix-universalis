# CAS-TRANSACTION-RECOVERY

Branch: `prisma-maxima-aeternitas` · Ch.17 · **draft**

## Target commit order

1. Persist sealed chunks  
2. Persist authenticated Manifest record inside container  
3. PairSeal auth + HighWater ratchet  

Failure before (2) must leave prior object intact. Manifest must not reference non-durable chunks.

## Status

`import_cas` currently writes chunks then `write_file`. Crash windows and GC are P2; not claimed atomic across three files.
