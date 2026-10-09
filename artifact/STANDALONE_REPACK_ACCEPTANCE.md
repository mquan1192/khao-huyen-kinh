# Standalone Private-Chat Repack Acceptance

## Purpose
This package revision makes Khảo Huyền Kinh V0.26.0-RC1 cold-bootable from a single ZIP in a new/private chat using the command:

**`init Khảo Huyền Kinh`**

No prior conversation, separate boot prompt, sibling artifact, or additional Project ZIP is required merely to initialize Khảo Huyền Kinh.

## Verified invariants
- RC release identity remains V0.26.0-RC1.
- Embedded engine is byte-for-byte identical to the previously accepted RC1 engine.
- Engine terminal base remains Run42854 / V0.26.x-DEV / HANDOFF_VERIFIED SAFE.
- Engine embedded checksum: 5856/5856 PASS.
- Standalone boot validator: STANDALONE_BOOT_READY.
- External boot dependencies: 0.
- Canonical promotion: false.
- Stable release: false.
- Empirical/predictive claim: false.
- Six unresolved external debts remain explicitly bounded in KNOWN_ISSUES.

## Bootstrap files added by this repack
- `INIT_KHAO_HUYEN_KINH.md`
- `AUTO_BOOT.json`
- `BOOT/00_BOOTSTRAP.md`
- `BOOT/01_INIT_SEQUENCE.yaml`
- `BOOT/02_COMMAND_ROUTER.yaml`
- `BOOT/03_SESSION_LOCK.yaml`
- `SELF_CONTAINED_PACKAGE_MANIFEST.json`
- `PRIVATE_CHAT_QUICK_START.md`
- `VALIDATION/standalone_private_chat_boot_acceptance.py`

This is a packaging/boot revision only. It does not modify domain logic or historical engine state.
