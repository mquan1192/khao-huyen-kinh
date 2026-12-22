# Tướng pháp: bản đồ khuôn mặt

`khuon_mat.yaml` ghi vùng nào trên mặt ứng với tuổi nào (流年部位) và mười hai cung (十二宮) nằm ở đâu. Trang Khuôn mặt (`/khuon-mat`) dùng tệp này để tra vị trí. Lời đoán hay dở của sách không chép vào repo.

| Khóa | Nội dung |
|---|---|
| `vung` | 80 vùng, phủ tuổi 1 đến 99, mỗi tuổi một vùng; `cho` là tọa độ trên hình vẽ của trang |
| `cung` | Mười hai cung: vị trí và hình bầu dục để tô |
| `doi_chieu` | Chỗ hai sách ghi khác nhau và cách trang chọn |

## Mức tin cậy

- Tuổi của các vùng: đồ hình trong 水鏡集 và bài ca trong 神相全編 khớp nhau, trừ vài chỗ ở tai và tuổi 15 ghi trong `doi_chieu`. Cả hai đọc bằng mắt trên ảnh bản khắc gỗ.
- Mười hai cung theo 水鏡集. Ở 神相全編 mới soát sáu cung đầu; lời hai sách gần như cùng một bản nên không tính là hai nguồn độc lập.
- Khóa `cung` trong từng vùng tuổi do KHK đối chiếu theo vị trí, sách không ghép hai bảng.
- Với nữ, sách chỉ ghi tính tuổi từ tai phải. Trang đổi bên mọi vùng có đôi là cách hiểu của KHK.

Kiểm: `cargo run -q -p khk-cong-cu -- kiem` (chạy trong `rust/`).
