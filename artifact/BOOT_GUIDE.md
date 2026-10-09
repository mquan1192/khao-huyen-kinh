# Boot Guide — V0.26.0-RC1 Standalone Private-Chat Package

## Minimal use
Upload this ZIP into a new/private chat and say:

**`init Khảo Huyền Kinh`**

That exact phrase is the canonical trigger. The package also recognizes `init khảo huyền kinh`, `init Khao Huyen Kinh`, and `init KHK`.

## Authoritative sequence
Use `INIT_KHAO_HUYEN_KINH.md` as the human-readable bootstrap and `BOOT/01_INIT_SEQUENCE.yaml` as the machine-readable sequence.

The boot must verify both:
1. wrapper `CHECKSUMS_SHA256.txt`;
2. `ENGINE/META/CHECKSUMS_FULL_RUN42854.sha256` from inside `ENGINE/`.

After verification, hydrate `BOOT/02_COMMAND_ROUTER.yaml`, `BOOT/03_SESSION_LOCK.yaml`, `CAPABILITY_MATRIX.yaml`, and `KNOWN_ISSUES.yaml`.

Historical release pointers inside `ENGINE/` are audit-only if they conflict with the wrapper RC identity.

No prior chat, external prompt, sibling artifact, or Project ZIP is required to initialize this artifact.
