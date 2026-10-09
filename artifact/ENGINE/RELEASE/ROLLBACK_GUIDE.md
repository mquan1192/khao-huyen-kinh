# Upgrade / Rollback Guide

- Treat every release ZIP as immutable.
- Upgrade by unpacking into a new directory and verifying checksums before boot.
- Preserve previous verified package until the new package completes cold-boot + regression acceptance.
- Rollback by restoring the previous immutable verified ZIP; do not cherry-pick state across profile/schema boundaries unless an explicit migration contract permits it.
