# Migration Guide — Run17654 → V0.9.0-RC1

- Do not mutate Run17654 in place.
- Unpack RC1 into a new directory and verify `RELEASE/CHECKSUMS_V0.9.0_RC1.sha256` when using the RC package.
- Historical research directories remain readable and are not rewritten.
- New public release contract is `1.0`; callers should use `RELEASE_RUNTIME/public_api.py`.
- Historical Calendar remains disabled; prior blocked state must not be converted to a default modern calendar.
- Profile IDs and conflicts are preserved; there is no silent universal-profile migration.
- Rollback is restoring the immutable Run17654 or RC1 ZIP, not mixing states across packages.
