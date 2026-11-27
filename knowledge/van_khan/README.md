# Văn khấn

Mỗi lễ một file trong `bai/`, gồm lúc cúng, sắm lễ, trình tự và bài khấn có chỗ trống. Công cụ `knowledge/tools/van_khan.py` điền sẵn ngày âm, can chi năm và tên Hành khiển, người dùng điền tên, nơi ở.

```bash
python knowledge/tools/van_khan.py --check
python knowledge/tools/van_khan.py --bai giao_thua --tin-chu "Nguyễn Văn A" --dia-chi "Quận 3, TP.HCM"
```

## Quy ước

- **Lối miền Nam làm gốc** (chủ nhà chốt ngày 27/11/2026: TP.HCM, Tiền Giang, Đồng Tháp). Chỗ miền Bắc làm khác ghi ở `sam_le.bac` và `di_ban`.
- **Văn khấn là tục lệ**, không có bản chuẩn duy nhất. `tin_cay: tuc_le`, không tính điểm, không phán tốt xấu.
- **Đối chiếu**: mỗi lễ phải có ít nhất 2 nguồn đọc được (`--check` chặn). Phần các bản trùng nhau thì giữ; phần lệch theo bản trùng nhiều nhất và ghi ở `di_ban`. Ý nào chưa đủ nguồn ghi rõ "chưa đối chiếu".
- **Bản quyền**: sách văn khấn in hiện đại (`loai: sach_in`) còn bản quyền. KHK không chép nguyên một bản nào; lời văn ở đây soạn lại theo khung chung của các bản đã so.
- **Trích nguồn** trong lời ghi bằng mã ở `nguon.yaml`, ví dụ `(vne_tao)`.
- **Chỗ trống**: `{tin_chu}`, `{dia_chi}`, `{ho}`, `{nguoi_mat}`, `{ten_be}` do người dùng điền; `{ngay_am}`, `{thang_am}`, `{nam_am}`, `{nam_cu}`, `{nam_moi}`, `{hk_*}`, `{hb_*}`, `{pq_*}` tự điền. Dòng mở đầu `[phat]` là câu Phật giáo, người dùng bỏ được.
- **Dữ liệu cá nhân**: công cụ không lưu tên, địa chỉ.

## File

| File | Nội dung |
| --- | --- |
| `nguon.yaml` | Sổ nguồn: sách cũ, sách in, báo, trang địa phương |
| `hanh_khien.yaml` | 12 vị Hành khiển, Hành binh, Phán quan theo chi năm, đối chiếu 5 bản |
| `bai/*.yaml` | Mỗi lễ một file |
