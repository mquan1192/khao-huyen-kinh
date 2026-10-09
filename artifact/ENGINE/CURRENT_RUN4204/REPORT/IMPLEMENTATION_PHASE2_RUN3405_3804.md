# KHẢO HUYỀN KINH — IMPLEMENTATION PHASE 2 / RUNS 3405–3804 CANDIDATE

Status: RESEARCH/IMPLEMENTATION CANDIDATE — NOT CANONICAL.

## Run grouping
- 3405–3504: full 協紀辨方書 Vol.11 用事 section materialization with source-preserving group/alias coverage.
- 3505–3604: Vols.20–31 month-factor profile + partial executable factor generator.
- 3605–3704: DLR 天盤/四課 construction, normal 三傳 chain, and correction of the Run3404 special-first bug.
- 3705–3784: source-derived 12-month 建除 golden fixtures + expanded regression harness.
- 3785–3804: Nguyễn Hiệp Kỷ witness registry, factor-coverage audit, integrity/consolidation.

## Material implementation delta
### Trạch Nhật
- Vol.11 coverage: 93/93 source action nodes are bound through 73 source-section rule records.
- Conditional clauses are not flattened: compound Yi, lunar-day exclusions, sub-action qualifiers, seasonal windows and candidate inheritance remain typed conditions.
- Full rule corpus currently exposes 129 unique factor labels.
- Factor generator V1 materializes 42 labels: month header selectors, 月建/月破/月厭/月刑/月害/劫煞/災煞/月煞, 建除十二日, direct stem/branch day selectors, plus limited 朔/十五/望 handling.
- Month boundary is explicitly upstream: month_index means the 協紀 節-based month and must not be substituted by Gregorian/lunar month number.

### Historical reproduction
- 12/12 source-derived 甲子 建除 fixtures from 卷20–31 pass.
- These are textual/computational reproduction tests only, not empirical efficacy tests.

### DLR
- Added 天盤 and 四課 construction.
- Stem lodging is version-bound to 六壬指南; the 景祐 skeleton is preserved separately.
- Added direct 克 detection, 比用 unique selection, partial 遙克, and normal 三傳 chaining.
- Corrected Run3404 design bug: FUYIN/FANYIN are modifiers, not unconditional branch overrides. 景祐 explicitly states special plates with 克 still use 克/比用/涉害 logic.
- 涉害 depth and special-state 三傳 remain not materialized.

### Vietnam calendar
- Added concrete 1918 official Hiệp Kỷ printed-witness metadata (VHv.2814) and preserved 1813 official-series transition as academic-secondary evidence.
- Historical Gregorian↔calendar conversion remains BLOCKED; neither a late witness nor an 1813 policy claim substitutes for annual witness tables/astronomical profile.

## Validation
- Legacy + new suite: 17 passed.
- 12 historical month-table fixtures pass.
- 93/93 action-node coverage assertion passes.
- No missing/YAML parse failures after consolidation.

## Remaining critical blockers
1. Resolve/calibrate the remaining 87 factor labels, starting with recurrent high-degree factors (四廢, 五墓, 往亡, 天願, 月恩, 四相, 時徳, 民日, 三合, 六合, etc.).
2. Build astronomical/jurisdiction-aware 節 boundary calculation before accepting Gregorian date input as end-to-end Trạch Nhật.
3. Extract actual Nguyễn annual calendar tables; do not infer them from Qing tables.
4. Materialize DLR 涉害 depth and source-specific special 三傳.
5. Add true historical worked DLR cases and more source-derived Trạch Nhật cases beyond table invariants.

## Next pointer
Run 3805. Recommended next: high-degree factor-formula closure + 節-boundary oracle, then DLR 涉害/special transmissions and Nguyễn witness-table extraction.
