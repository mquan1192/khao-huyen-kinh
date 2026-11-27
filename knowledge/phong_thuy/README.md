# Phong thủy

Bước P1 của kế hoạch Phong thủy, chỉ có khung tra cứu:

- `son24.yaml`: 24 sơn, độ tâm của mỗi sơn, quái và phương.
- Tam nguyên cửu vận theo năm. Ví dụ năm 2024 đến 2043 là vận 9, Hạ nguyên.

Phần này không chấm nhà và không phán tốt xấu.

```bash
python knowledge/tools/phong_thuy.py --check
python knowledge/tools/phong_thuy.py --huong 172     # Tọa Nhâm hướng Bính
python knowledge/tools/phong_thuy.py --nam 2026      # Hạ nguyên, vận 9 (2024–2043)
```

## Quy ước

- **Nguồn**: sổ nguồn ở `nguon.yaml`, gồm các sách cổ có bản chép trên Wikisource.
  - Thứ tự vòng 24 sơn theo *Thiên Ngọc Kinh nội truyện*.
  - Mốc Tam nguyên (Thượng nguyên từ năm Giáp Tý 1504, mỗi nguyên 60 năm) theo *Dương Trạch Thập Thư*, khớp với mô-đun Bát Trạch.
- **Suy luận ghi rõ**:
  - Độ số chia đều 15 độ mỗi sơn. Sách cổ không ghi độ.
  - Mỗi vận 20 năm theo các sách Huyền Không đời sau.
  - Hai điểm này đều được ghi trong kết quả. Bước P0 sẽ đối chiếu.
- **Để bước sau**: nguyên long, âm dương Huyền Không, kiêm hướng, phi tinh. Các phần này mỗi trường phái nói khác nhau, nên chờ đọc đủ sách rồi chốt theo quy tắc trùng nhiều sách nhất.
