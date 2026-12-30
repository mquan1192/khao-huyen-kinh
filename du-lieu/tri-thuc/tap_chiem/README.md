# Tạp chiêm: giải mộng, điềm lạ theo giờ, Tiểu Lục Nhâm

Thư mục này là dữ liệu cho phần tra cứu dân gian, trang KHK hiện chưa có. Nguồn là hai bản chữ trên zh.wikisource: 周公解夢 (Chu Công Giải Mộng) và 玉匣記 (Ngọc Hạp Ký).

| File | Nội dung |
|---|---|
| `giai_mong.yaml` | 988 điềm mộng trong 27 mục, mỗi điềm một câu Hán và một câu Việt |
| `diem_theo_gio.yaml` | 12 loại điềm lạ (máy mắt, ù tai, hắt hơi, nóng tai...) theo 12 giờ. Máy mắt và ù tai chia trái, phải |
| `tieu_luc_nham.yaml` | Tiểu Lục Nhâm: cách bấm, sáu cung, bài thơ và lời Việt |

## Mức tin cậy

- 周公解夢 đề tên Chu Công là gán theo lệ cũ; bản chép không ghi bản gốc.
- Mỗi điềm chỉ có một sách làm chứng. Dữ liệu này chưa qua đối chiếu nhiều sách như các bảng trong `du-lieu/so-nguon/doi_chieu.yaml`.
- Trong 周公解夢 có những điềm trái nhau, vì sách gom nhiều lời truyền. Trang nên hiện đủ các điềm khớp, không chọn hộ người xem.
- Bản chép 玉匣記 có nhiều chữ sai. Câu Hán giữ nguyên, chỗ phải đoán nghĩa ghi ở `nghi`.
- 夢占類考 (Mộng Chiêm Loại Khảo, năm 1585, đọc trọn trên ảnh ngày 30/12/2026) là tập truyện mộng trong sử xếp theo loại, không có bảng điềm nào để đối chiếu, nên không thêm hay sửa điềm trong `giai_mong.yaml`.
- 玉匣記 không nói cách tính tháng nhuận cho Tiểu Lục Nhâm.
- `nen_an` là các điềm nên ẩn trên trang: nói tới tự làm hại mình mà sách khen, hoặc nói thẳng chuyện phòng the.

Lời Việt là bản dịch tóm. Ngày 31/12/2026 Claude đã soát lại toàn bộ với câu Hán và với bản chép 夢解全書 (Mộng Giải Toàn Thư); chưa có người đọc duyệt. Với các câu về bệnh tật, trang cần nhắc người đọc đi khám.

## Kiểm

```
cargo run -q -p khk-cong-cu -- kiem          # chạy trong rust/
cargo run -q -p khk-cong-cu -- truc-tuyen    # tải lại các trang, so từng câu Hán
```
