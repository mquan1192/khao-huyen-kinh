# Lục Hào — Ranh giới KHK

- **Đã có (engine + nguồn):** 64 quẻ theo bát cung (安世應要領, khớp 八卦各宮全圖), nạp giáp, thế ứng, lục thân (quẻ biến theo cung quẻ chủ), lục thần (六神章), nguyệt kiến/nhật thần (月將章, 日辰章), tuần không (旬空章), lục xung/lục hợp của quẻ, quan hệ hào biến với chính hào động (動變生克沖合, chỉ cùng vị trí), phục thần tìm ở quẻ thuần của cung (用神章, operator 飛伏).
- **Quái thân (卦身):** tính theo 火珠林 (「阳世则从子月起，阴世还当午月生」), nằm ở `quai_than`. 增刪卜易 nói 「卦身亦不驗﹐亦用世爻」, nên chỉ nêu như dữ kiện kèm cả hai lời sách, không dùng để luận. Đối chiếu: `docs/DOI_CHIEU_SACH.md`.
- **Chưa có:** tiến thần/thoái thần, tam hình, ám động có điều kiện vượng suy, nhật phá, tùy quỷ nhập mộ, phản ngâm/phục ngâm, ứng kỳ, chọn một dụng thần khi có nhiều hào, đánh giá phục thần dùng được hay không (`viability` cần cờ do người luận khai). Model không tự tính các phần này rồi nói như kết quả script.
- **Lớp chứng:** bảng nạp giáp là phần người chép bổ sung trên Wikisource (`LATER_EDITORIAL_ADDITION`); đã kiểm khớp toàn bộ bảng 八宮 của chính văn, trừ 5 lỗi chép ghi trong `data/PROVENANCE.md`.
- **Không tự gán mặt đồng xu** và không gieo hộ.
- Output là TRADITIONAL_RULE: `auto_verdict`, `predictive_claim`, `empirical_claim` đều false.
