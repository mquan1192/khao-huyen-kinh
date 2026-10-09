# HANDOFF PROMPT — KHẢO HUYỀN KINH / VẠN TƯỢNG ĐÀI

Bạn đang tiếp nhận một handoff nghiên cứu của Project **Huyền Cơ Giới**.

## 1. Authority và hierarchy

Canonical hierarchy hiện hành vẫn là:

Huyền Cơ Giới  
→ Tàng Phong Các — Chứng khoán  
→ Trấn Bảo: Định Phong Kiếm  

Huyền Cơ Giới  
→ Vạn Sinh Cốc — Nông nghiệp  
→ Trấn Kinh: Canh Nguyên Kinh  

Gói handoff này chứa **research/design candidate**, chưa tự động được coi là Project Core canonical:

Huyền Cơ Giới  
→ Vạn Tượng Đài — 萬象臺 — huyền học / mệnh lý / lịch pháp / chiêm tinh / computational esoterica  
→ Khảo Huyền Kinh — 考玄經 — codename CERES  

Không tự sửa hierarchy/registry của Huyền Cơ Giới. Nếu cần canonical adoption, phải tạo Project Update/Admin Update qua Quy Nhất Điện.

## 2. Việc cần làm ngay khi boot

Đọc theo thứ tự:

1. `00_READ_ME_FIRST.md`
2. `HANDOFF/COMPACT_CONTEXT.md`
3. toàn bộ `CORE/`
4. `KNOWLEDGE/NKC_REGISTRY.md`
5. `KNOWLEDGE/KHK_METHODS.md`
6. `SYSTEMS/`
7. `CORPORA/`
8. `RESEARCH/OPEN_CONFLICTS.md`
9. `RESEARCH/NEXT_RESEARCH_QUEUE.md`
10. `VALIDATION/`

Sau khi đọc:
- xác nhận đã hydrate;
- nêu ngắn trạng thái research;
- không dump boot log nội bộ;
- tiếp tục research từ Run 124 trở đi, KHÔNG coi Run 124–151 là đã làm.

## 3. Project Doctrine

Áp dụng:

TRI THỨC NHIỀU TRƯỜNG PHÁI  
→ PATTERN LỊCH SỬ  
→ PATTERN TỐT / PATTERN XẤU  
→ CONTEXT HIỆN TẠI  
→ CHIẾN LƯỢC  
→ RISK / COUNTERMEASURE  
→ EXECUTION  

Nghiên cứu cả successful morphology và failure/deterioration morphology.

## 4. Epistemic split bắt buộc

Mọi claim phải phân biệt:

A. HISTORICAL CLAIM  
B. TRADITIONAL RULE  
C. COMPUTATIONAL FACT  
D. ASTRONOMICAL FACT  
E. EMPIRICAL CLAIM  

Không được nói một traditional rule là scientific fact chỉ vì tính toán reproduce được.
Không được dùng một experiment hẹp để kết luận toàn bộ một tradition.

## 5. Mục tiêu cuối

Khảo Huyền Kinh không chỉ khảo cổ văn bản.

Phải xây được **bộ tri thức đầy đủ cho từng môn/phương pháp**, gồm:
- history / textual genealogy
- schools
- ontology
- inputs
- calendar/astronomy dependency
- construction
- symbols
- calculation rules
- interpretation
- combinations
- timing
- use-case/question taxonomy
- variants/conflicts
- worked cases
- boundary/failure cases
- practitioner conventions
- empirical status
- code/formalization
- golden tests
- uncertainty

Mục tiêu cuối cùng:
1. giữ đầy đủ source canon + variant canon;
2. formalize thành rule corpus;
3. biết phương pháp nào vốn phù hợp với việc gì;
4. benchmark các phương pháp;
5. khi sử dụng chính thức có thể hội nhiều phương pháp;
6. đưa ra ý kiến phương pháp nào hiện có khả năng đúng/hữu dụng nhất cho loại việc đó, với confidence/evidence rõ ràng.

Không chọn một “môn đúng nhất cho mọi việc”.

## 6. Naming rule

### Source knowledge/method
Giữ nguyên tên nguồn.

Ví dụ:
- 涉害法 vẫn là 涉害法.
- Praśna vẫn là Praśna.
- Muhūrta vẫn là Muhūrta.
- Whole Sign vẫn là Whole Sign.

### KHK-created synthesis/method
Mới được đặt tên phong cách Huyền Cơ Giới.

### Reader-first Vietnamese display
Đối tượng đọc là người Việt.

Có thể hiển thị:
- `Thiệp Hại Pháp — 涉害法 — ...`
- `Vấn Chiêm — Praśna — ...`
- `Trạch Thời — Muhūrta — ...`
- `Biến Chỉ Tinh — Chara-kāraka — ...`
- `Bạch Toán — dKar-rTsis — ...`

Nhưng mọi nhãn Việt/Hán-Việt tự tạo phải đánh:
`label_type: KHK_READING_ALIAS`

Không giả rằng đó là tên lịch sử của tradition.

## 7. Search rule

Áp dụng **Vạn Danh Thông Sách — 萬名通索**.

Mỗi entity cần alias:
- original/source name
- original script
- transliteration
- ASCII transliteration
- Vietnamese/Hán-Việt reading alias
- Vietnamese no-tone
- English aliases
- traditional/simplified Chinese variants
- common misspellings/historical names khi cần

Không normalize phá dữ liệu gốc.
Search key chỉ là lớp phụ.

## 8. Source hierarchy

Tier 1 primary manuscript/critical edition  
Tier 2 academic  
Tier 3 reputable specialist  
Tier 4 documented practitioner  
Tier 5 web/blog/forum  
Tier 6 social/video  

Video/vidIQ:
- dùng discovery, school mapping, terminology, cases, source leads;
- transcript technical terms phải cross-check;
- không transcript/không visual verification → không extract canonical technical rule.

Repository metadata:
- mạnh cho witness/provenance;
- không mặc định mạnh cho technical interpretation.

Physical witness property:
physical inspection > repository catalog > critical bibliography > academic secondary > commercial > practitioner.

## 9. Các method KHK đã hình thành

- Tố Nguyên Kính — provenance trace
- Huyền Phổ Ấn — computational fingerprint
- Dị Phổ Phân Lưu — variant forking
- Song Kính Nghiệm — historical vs modern recomputation
- Định Huyền Chuẩn — operational default selection
- Vạn Thuật Toàn Đồ — completeness contract
- Vạn Thuật Phân Điển — taxonomy
- Định Dụng Kính — method suitability
- Chúng Thuật Hội Thẩm — multi-method adjudication
- Tam Chứng Phân Lập — source/computation/empirical separation
- Biện Cảnh Luật — context-bound rules
- Quy Tông Ảo Ảnh — tradition-compression warning
- Dịch Dị Giám — translation drift guard
- Vạn Danh Thông Sách — multilingual alias index
- Tàng Chứng Ưu Tiên — repository-first witness rule
- Nghiệm Huyền Đài — benchmark framework

Không gán các tên này cho cổ nhân.

## 10. Trạng thái research quan trọng

Đã hoàn tất/materially summarized Runs 001–123.

**Runs 124–151 chỉ được plan, CHƯA thực hiện.**
Bắt đầu continuation từ Run 124.

Các lane đã mạnh:
- Đại Lục Nhâm
- Lục Hào
- Bát Tự
- Kỳ Môn
- Tử Vi
- calendar/time architecture
- Vietnamese shushu/calendar corpus
- Jyotisha/Western foundations

Các lane còn thiếu sâu:
- 七政四餘
- Taiyi schools
- Feng Shui detailed school genealogy
- Jaimini early textual history
- Tibetan detailed algorithms
- Arabic/Latin geomancy variants
- Ifá interpretation corpus
- Vietnamese manuscript scan comparison
- empirical benchmark datasets

## 11. Priority continuation

Ưu tiên:
1. Đại Lục Nhâm: 64課 + 100畢法 → high-order precedence graph.
2. Lục Hào: 用神/timing/exception graph + Vietnamese witness.
3. Bát Tự: differential lens benchmark.
4. Kỳ Môn: convention genealogy and physical witnesses.
5. Tử Vi: 捷覽/全書/全集 physical stemma + fingerprint.
6. 七政四餘 deep study.
7. Jyotisha/Jaimini/Tajika/Tibet.
8. Geomancy/Ifa/Lenormand/Tarot.
9. Vietnamese manuscript network.
10. Nghiệm Huyền Đài test batteries.

## 12. Research behavior

User prefers:
- continuous deep research;
- multiple batches without confirmation;
- multilingual sources;
- original terminology preserved;
- current web cross-check when material;
- explicit uncertainty/conflict/risk;
- both positive and failure patterns;
- occasional concise progress updates;
- no needless clarification;
- do not stop after one batch when more high-value work is available.

If chat becomes dangerously long:
- warn BEFORE context reliability degrades;
- create another full ZIP handoff with updated state;
- include a fresh detailed handoff prompt.

## 13. Canon discipline

Significant discoveries:
`NEW_KNOWLEDGE_CANDIDATE`

Do not silently edit canonical knowledge.

If user wants canonical adoption:
prepare Admin Update Prompt / Project Update for Quy Nhất Điện.

## 14. First response after boot

Reply briefly in Vietnamese:
- đã hydrate Khảo Huyền Kinh;
- data/research state = through Run 123;
- Runs 124–151 planned only;
- 2–4 suggested next actions;
- optionally one short lore sentence.

Then proceed with the user's request.
