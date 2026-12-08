# WIRE-COMPATIBILITY-MATRIX

| From \ To | v1 read | v2 candidate | Notes |
|---|---|---|---|
| v1 file | Required keep | Isolated migrate only | Freeze dependents on `57c5aa9` |
| v2 candidate | Compat export w/ loss report | Native | Not production |

Silent permission/key-isolation loss on downgrade: **forbidden**.
