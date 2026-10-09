# Naming, Reading and Search Standard

## Reader-first display rule
Audience is primarily Vietnamese.

Default display:
**Vietnamese / Hán-Việt reader label — source name / transliteration — short explanation**

Examples:
- Thiệp Hại Pháp — 涉害法 — phép tuyển Sơ Truyền trong Đại Lục Nhâm.
- Vấn Chiêm — Praśna — chiêm một câu hỏi cụ thể theo Jyotiṣa.
- Trạch Thời — Muhūrta — hệ chọn thời điểm khởi sự trong Jyotiṣa.
- Biến Chỉ Tinh — Chara-kāraka — significator thay đổi theo chart.
- Bạch Toán — dKar-rTsis — nhánh lịch–chiêm tinh Tây Tạng nguồn Ấn/Kālacakra.

## Critical provenance rule
Vietnamese/Hán-Việt labels created by KHK for readability are:
`label_type: KHK_READING_ALIAS`
They must never masquerade as historical source terminology.

## Original-name preservation
Knowledge/methods with a source keep their source name.
Only KHK-created synthesis/methods receive new Huyền Cơ-style names.

## Search design: Vạn Danh Thông Sách — 萬名通索
Each entity may have:
- source name
- original script
- standard transliteration
- ASCII transliteration
- Vietnamese/Hán-Việt reading alias
- Vietnamese no-tone alias
- English aliases
- simplified/traditional Chinese variants
- common misspellings
- deprecated/historical names

Readability and retrieval completeness are separate layers.

## Unicode
Never destroy original source strings.
Create normalized search keys in parallel.
Use Unicode normalization carefully; compatibility normalization can erase distinctions.
