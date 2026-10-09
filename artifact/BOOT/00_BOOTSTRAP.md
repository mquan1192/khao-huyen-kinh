# Optional external persona interface A1
Read EXTERNAL_PERSONA/ATTACH_CONTRACT.md. Without an explicitly bound, validated separate attachment, execute the original native boot below.

# 00_BOOTSTRAP — Khảo Huyền Kinh V0.26.0-RC1

This is the authoritative bootstrap for a new/private chat.

When the user says **`init Khảo Huyền Kinh`**, perform a full standalone cold boot from this package. Do not require prior chat history and do not request any other project file.

Boot order is defined in `01_INIT_SEQUENCE.yaml`.

Authority order:
1. wrapper `CURRENT_RELEASE_POINTER.yaml` + `RELEASE_MANIFEST.json` for RC identity;
2. wrapper `CAPABILITY_MATRIX.yaml` + `KNOWN_ISSUES.yaml` for user-facing capability boundaries;
3. `ENGINE/ARTIFACT_MANIFEST.json` + Run42854 checksum for executable/research engine state;
4. historical release pointers inside `ENGINE/` are archive/audit only when they conflict with wrapper RC identity.

Never cascade-boot sibling artifacts.
