<!-- BEGIN qkit:writing-style -->
## Văn phong và dịch (gói q-write 4.3.0)

- Viết, sửa hoặc dịch báo cáo, report, tài liệu, mail, biên bản, chat, ticket, bài viết, hướng dẫn, release note, prompt: dùng skill loại tài liệu của dự án trước (nếu có), sau đó skill `writing-style-check`, rồi chạy cổng tự soát của skill đó **trước khi trả lời hoặc ghi file**. Văn bản trong HTML, Excel, Word, PowerPoint do mình tạo cũng áp dụng.
- Báo cáo / tài liệu tiếng Việt theo `writing-style-check` `references/style-guide-vi.md` § 1.1: giọng trung tính, dựa số liệu; tiêu đề → mục đích / phạm vi → phương pháp → kết quả (câu dẫn, "Nhận xét:" / "Kết luận:") → điều kiện → kết luận, "Định hướng:"; số dạng 1.234,5; ngày dd/mm/yyyy.
- Dịch: dùng skill `write-translate` (`references/translation-tone.md`, `translation-check.md`); sau khi dịch, tự soát theo ngôn ngữ đích (`ng-vocab-<lang>.md`, `ai-tells-a-b.md`, `ai-tells-c-f.md`); chỉ sửa câu chữ, không đổi nghĩa.
- Không để dấu vết văn AI (dàn dựng "không phải X mà là Y", câu chốt, bộ ba gượng, gạch ngang dài dày, in đậm trang trí, lời chatbot) — theo `ai-tells-a-b.md`, `ai-tells-c-f.md`; văn bản tiếng Việt: một cách xưng hô, Unicode NFC (`vietnamese-register-address.md`, `vietnamese-register-terms.md`).
- Quy tắc và glossary riêng của dự án (khóa `project_rules`, `glossary` trong `.writing-style/style.config.json`) được ưu tiên hơn skill.
- Giữ đúng số, ngày, mã, tên, thuật ngữ; tách sự thật / suy luận / đề xuất; không thêm điều nguồn không có.
- Lệnh máy của bộ: `q` (`.claude/qkit/bin/q`, hook mở phiên tự tải và kiểm SHA-256, không commit). Soát chữ: `q write lint-text <file>`; so số liệu: `q write fact-check`.
<!-- END qkit:writing-style -->

<!-- BEGIN khk-kb -->
## KB dự án (gói q-kb 4.3.0)

- Hỏi về dự án (môn nào tính gì, sách nào, quyết định nào, file nào): tra KB trước bằng `/kb-search <câu hỏi>` hoặc `q kb search "<từ khóa>" --top 5`. Mục lục: `kb/khk/du-an/INDEX.md`.
- Mọi PR có sửa `skills/`, `du-lieu/`, `web/`, `rust/`, `docs/`, `README.md` hoặc `CLAUDE.md`: chạy trong `rust/` lệnh `cargo run -q -p khk-cong-cu -- sinh` rồi commit cả tệp sinh và thư mục `kb/`. `cargo test` đỏ nếu tệp sinh hoặc KB lệch với repo.
- Quyết định mới của chủ dự án, điểm còn mở: thêm một dòng vào `kb/khk/du-an/notes.md` (trang viết tay) trong cùng PR. Quyết định cũ nằm ở `kb/khk/du-an/topics/quyet-dinh-*.md`.
- Không sửa tay `kb/khk/du-an/INDEX.md`, `modules/*.md`, `docs/DOI_CHIEU_SACH.md` và các JSON có ghi chú "sinh bởi khk-cong-cu"; sửa YAML trong `du-lieu/` rồi chạy `sinh`.
- Chỉ mục tìm kiếm ở `.qkb/cache/` không commit; hook mở phiên tự cập nhật.
- Chi tiết: `kb/khk/du-an/topics/cap-nhat-kb.md`.
<!-- END khk-kb -->

<!-- BEGIN khk-kiem -->
## Kiểm trước khi merge

Các lệnh cargo trong `README.md`, mục "Kiểm tra trước khi merge", chạy trong `rust/`. Thêm thư viện mới phải hỏi chủ dự án. Bản Python đã gỡ khỏi repo ngày 22/12/2026; muốn xem lại thì dùng commit ghi ở `REMOTE_SOURCE_PROFILE.json`, không đưa tệp cũ trở lại `main`.
<!-- END khk-kiem -->
