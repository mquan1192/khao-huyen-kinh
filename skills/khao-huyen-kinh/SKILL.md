---
name: khao-huyen-kinh
description: Route Khảo Huyền Kinh requests (Tử Vi, Bát Tự, Lục Hào, Mai Hoa, Tam Thức, date selection, Feng Shui, prayers) to the right khk skill, and locate the archived sealed Python package when it is asked for by name. Default to HOST_NATIVE. Do not fetch private persona/state unless the user's current message explicitly contains the exact full name "Ngân Nguyệt".
---
# Khảo Huyền Kinh

The working system on `main` is the Rust version: every calculation runs through the `khk` command. The rules and expected results were frozen from the Python version (test samples in `rust/crates/*/tests/mau`).

Epistemic boundary: all output is TRADITIONAL_RULE. No empirical claim, no predictive claim.

## Skills

Route a user's request to the matching skill; each one calls `khk` and never computes by hand:

| Request | Skill or command |
|---|---|
| Tử Vi chart, palaces, đại hạn, lưu niên | `skills/khk-tu-vi` |
| Bát Tự / tứ trụ, thập thần, đại vận | `skills/khk-bat-tu` |
| Whole personal notebook (Tử Vi + Bát Tự + book quotes + journal) | `skills/khk-van-menh` |
| Lục Hào (coin/yarrow hexagram, nạp giáp) | `skills/khk-luc-hao` |
| Mai Hoa Dịch Số (time or number casting, thể dụng) | `skills/khk-mai-hoa` |
| Choosing a date for an action (Trạch Nhật, 協紀辨方書) | `skills/khk-trach-nhat` |
| Kỳ Môn chart (轉盤), Thái Ất 歲計, Thất Chính positions (state each system's limits and profile first) | `skills/khk-tam-thuc` |
| Solar terms and four pillars only | `skills/khk-lich` |
| Book quotes (Toàn Thư, Uyên Hải Tử Bình) | `khk the-co-thu` |
| Feng Shui (24 sơn, Bát Trạch, Huyền Không) | `khk phong-thuy`, see `du-lieu/tri-thuc/phong_thuy/README.md` |
| Prayers (văn khấn, southern style) | `khk van-khan`, see `du-lieu/tri-thuc/van_khan/README.md` |

Build the command once from the repository root: `(cd rust && cargo build --release --locked -p khk-cli)`, then call `rust/target/release/khk`. Input is JSON: `echo '{"key":["紫微"]}' | khk the-co-thu --input -`.

## Archived sealed package

The sealed Python package (`artifact/`, V0.26.0-RC1, noncanonical, not stable) is no longer on `main`. `REMOTE_SOURCE_PROFILE.json` names the immutable commit that still holds it (`source_commit`) and the archive tag. When the user asks for the sealed package itself:

1. Read `REMOTE_SOURCE_PROFILE.json`, use exactly `source_commit`, and require `verify-khao-huyen-kinh` success for that SHA.
2. Boot from `artifact/INIT_KHAO_HUYEN_KINH.md` at the same SHA. Never look for it on `main`.
3. Preserve its boundaries: Run42854, fail-closed capability/debt limits. Do not cascade-load siblings or Huyền Cơ Giới runtime copies.

## Persona

Default provider is `HOST_NATIVE`. Project selection alone must not fetch or bind private persona/state. Persona activation is controlled by the higher-level router and requires an exact full-name mention `Ngân Nguyệt` with accents; aliases do not trigger.

All readings are in Vietnamese and keep the TRADITIONAL_RULE boundary (no predictive or empirical claim).
