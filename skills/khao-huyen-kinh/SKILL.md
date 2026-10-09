---
name: khao-huyen-kinh
description: Initialize and operate Khảo Huyền Kinh from its verified private GitHub source. Default to HOST_NATIVE. Do not fetch private persona/state unless the user's current message explicitly contains the exact full name "Ngân Nguyệt".
---
# Khảo Huyền Kinh
Resolve `main` to an immutable commit SHA and require `verify-khao-huyen-kinh` success for that exact SHA. Read `REMOTE_SOURCE_PROFILE.json`, then boot from `artifact/INIT_KHAO_HUYEN_KINH.md` at the same SHA.

Preserve RC boundaries: V0.26.0-RC1, noncanonical, not stable, no empirical/predictive claim, Run42854, fail-closed capability/debt limits. Do not cascade-load siblings or Huyền Cơ Giới runtime copies.

Default provider is `HOST_NATIVE`. Project selection alone must not fetch or bind private persona/state. Persona activation is controlled by the higher-level router and requires an exact full-name mention `Ngân Nguyệt` with accents; aliases do not trigger.
