# Bảng ngày của 諏吉寶鏡圖

`bao_kinh_do.json` chép 60 ngày can chi, mỗi ngày đủ mười hai tháng, từ bản khắc 增補諏吉寶鏡圖, tựa năm 1797 ([ảnh trên Internet Archive](https://archive.org/details/20260504_20260504_0354)). Sách soạn theo 協紀辨方書 nên dùng để thử bảng thần sát của KHK.

| Khóa | Nội dung |
|---|---|
| `ngay`, `to`, `nap_am`, `trung_cung` | can chi ngày, tờ ảnh, nạp âm, sao nhập trung cung |
| `thang` | mười hai ô, tháng Giêng tới tháng Chạp: `truc` trực, `tot` cát thần, `xau` hung thần, `viec` việc nên và kiêng |
| `gio` | thần của mười hai giờ, từ giờ Tý |
| `tuoi`, `khac` | lời luận theo tuổi, hướng thần và ghi chú khác của ngày |
| `chac`, `ghi_chu` | mức chắc chắn khi đọc ảnh, ghi chú của người chép |

Bảng chép tay từ ảnh, chữ đọc chưa chắc có dấu `？`. Chữ khắc của sách cũng có chỗ sai, nên mỗi sao có thể lệch vài ô.

Test `khop_bao_kinh_do` trong `rust/crates/khk-trach-nhat/src/than_sat.rs` so từng ô. Sao nào có ở cả hai bên mà lệch quá 12 trên 720 ô thì test báo đỏ, trừ năm sao:

- 復日, 天德: sách theo cách khác KHK, xem `du-lieu/so-nguon/doi_chieu.yaml`.
- 月德, 王日: sách ghi sót nhiều ô và có ô lẫn sang ngày khác.
- 天狗: sách chỉ ghi ở tháng 7.
