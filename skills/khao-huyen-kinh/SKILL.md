---
name: khao-huyen-kinh
description: Initialize and operate Khảo Huyền Kinh from its verified private GitHub source. Default to HOST_NATIVE. Do not fetch private persona/state unless the user's current message explicitly contains the exact full name "Ngân Nguyệt".
---
# Khảo Huyền Kinh
Resolve `main` to an immutable commit SHA and require `verify-khao-huyen-kinh` success for that exact SHA. Read `REMOTE_SOURCE_PROFILE.json`, then boot from `artifact/INIT_KHAO_HUYEN_KINH.md` at the same SHA.

Preserve RC boundaries: V0.26.0-RC1, noncanonical, not stable, no empirical/predictive claim, Run42854, fail-closed capability/debt limits. Do not cascade-load siblings or Huyền Cơ Giới runtime copies.

Default provider is `HOST_NATIVE`. Project selection alone must not fetch or bind private persona/state. Persona activation is controlled by the higher-level router and requires an exact full-name mention `Ngân Nguyệt` with accents; aliases do not trigger.

## Use-layer skills (outside the sealed package)
Route a user's request to the matching skill; each one calls the checksum-verified engine through its own CLI and never computes by hand:

| Request | Skill |
|---|---|
| Tử Vi chart, palaces, đại hạn, lưu niên | `skills/khk-tu-vi` |
| Bát Tự / tứ trụ, thập thần, đại vận | `skills/khk-bat-tu` |
| Whole personal notebook (Tử Vi + Bát Tự + book quotes + journal) | `skills/khk-van-menh` |
| Lục Hào (coin/yarrow hexagram, nạp giáp) | `skills/khk-luc-hao` |
| Mai Hoa Dịch Số (time or number casting, thể dụng) | `skills/khk-mai-hoa` |
| Choosing a date for an action (Trạch Nhật, 協紀辨方書) | `skills/khk-trach-nhat` |
| Kỳ Môn chart (轉盤), Thái Ất 歲計, Thất Chính positions (state each system's limits and profile first) | `skills/khk-tam-thuc` |
| Solar terms and four pillars only | `skills/khk-lich` |
| Book quotes (Toàn Thư, Uyên Hải Tử Bình) | `knowledge/tools/cards.py` |

All readings are in Vietnamese and keep the TRADITIONAL_RULE boundary (no predictive or empirical claim).
