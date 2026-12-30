# Mã Rust: khk-trach-nhat

<!-- Trang sinh tự động (trong rust/): cargo run -q -p khk-cong-cu -- sinh. Đừng sửa tay; sửa tệp nguồn rồi sinh lại. -->

- Nguồn: `rust/crates/khk-trach-nhat/` · State: current

## Tệp

Trạch Nhật KHK: chọn ngày giờ theo 欽定協紀辨方書 (chuỗi operator engine run 42854)

- `rust/crates/khk-trach-nhat/src/chon_ngay.rs`: Xét từng ngày và tìm ngày: bản Rust của chuỗi operator mà gate `practical_source_operator_gate_p1` gọi qua `search_dates_safe`: `planner_search_j3` → `planner_core_j3` → `future_date_api_d3` (`action_evaluator_d3`, `date_decision_d2` gồm `balance_resolver_d2`, `adjudicator_d2`, `formal_ranker_d2`), `compatibility_envelope_j2` (`personal_time_compat_j2`, `site_action_compat_j2`), `user_constraints_j3`, `hour_table_j1` (bảng giờ quyển 32 đã kiểm, hoặc `hour_selector_d3`).
- `rust/crates/khk-trach-nhat/src/du_lieu.rs`: Bảng của engine (YAML trong `artifact/ENGINE`), đã đổi sang `data/xjbf.json` bởi `sinh_trach_nhat.py` và nhúng vào tệp chạy.
- `rust/crates/khk-trach-nhat/src/lib.rs`: Trạch Nhật KHK: tìm ngày giờ cho một việc theo 欽定協紀辨方書.
- `rust/crates/khk-trach-nhat/src/mui_gio.rs`: Múi giờ theo `zoneinfo.ZoneInfo` của Python, đủ cho engine Trạch Nhật.
- `rust/crates/khk-trach-nhat/src/than_sat.rs`: Thần sát của một ngày: bản Rust của `CURRENT_RUN21354/XJBF/unified_factor_engine_d1.py` (`UnifiedXJBFFactorEngineD1.generate`) và `CURRENT_RUN21454/XJBF/special_context_engine_d1.py` (伏日, 社日, 土王用事 theo các profile mặc định của planner J3).
- `rust/crates/khk-trach-nhat/src/thien_van.rs`: Lịch của engine: kinh độ Mặt Trời từ bảng tiết khí JPL (shim thay `swisseph`), tháng tiết lúc trưa, và thời điểm giao các tiết mốc trong năm.
