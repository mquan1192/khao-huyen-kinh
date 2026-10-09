# Khảo Huyền Kinh — Implementation Phase 3 — Run 3805–4204

**Status:** BATCH CLOSED / CHECKPOINT CLOSED / PHASE-A EXECUTION PARTIAL  
**Canonical hierarchy:** unchanged. All deltas remain `NEW_KNOWLEDGE_CANDIDATE`.

## 1. Executive result

Run3805–4204 materially advances the executable substrate but intentionally does **not** declare the traditional systems complete.

### Trạch Nhật
- Vol.11 action corpus remains 93/93 action nodes through 73 source sections.
- Factor registry remains 129 unique labels.
- Materialized factor labels increased **42 → 75**.
- New V3 factor formulas include high-degree factors such as 天願, 月恩, 四相, 時徳, 王/官/守/相/民日, 五墓, 四耗, 四廢, 四忌, 四窮, 天赦, 天恩, 母倉, 八專, 五合, 五離, 解神, 九空, 九坎/九焦, 五虛, 復日, 三合, 六合, 五富, 臨日, 地囊, 土符, 往亡.
- Editorial corrections in 協紀 are represented explicitly rather than overwriting transmitted readings. 天願 and 地囊 are key examples.
- `三合` month-12 source/table anomaly is retained as an OPEN conflict; the derived executable profile follows the text's stated general principle and emits a warning.
- `TrachNhatEngineV3` now accepts the expanded factor layer and returns an explicit coverage warning: 54/129 labels remain unresolved.

### Modern calendar / solar-term substrate
- Added a modern **fixed-qi** solar-term resolver using Swiss Ephemeris solar longitude.
- XJBF month index is determined by the 12 `節` boundaries: 立春 315°, 驚蟄 345°, 清明 15° ... 小寒 285°.
- Added a proleptic-Gregorian day Ganzhi function under the explicit policy `CIVIL_MIDNIGHT_LOCAL`.
- External regression fixtures match Hong Kong Observatory February 2026 data, including Li Chun near `2026-02-04 04:02 HKT` and `2026-02-04 = 己酉`.
- **Safeguard:** this is a modern astronomical/computational profile, **not** a historical Vietnamese calendar reconstruction.

### Đại Lục Nhâm
- Preserves Run3804 correction: 伏吟/返吟 do not override existing 克; existing 克 is evaluated first.
- Added executable no-ke 伏吟 worked profile with later received witness fixtures:
  - 壬辰 → 亥 / 辰 / 戌
  - 丁卯 → 卯 / 子 / 午
- Added a later-witness yang 八專 worked profile; 甲寅 example with 辰時丑將 reproduces 丑 / 亥 / 亥.
- Added partial 返吟無克 profile bound to 景祐.
- **Not silently completed:** 涉害 depth counting, special continuation after 克, yin 八專, 別責/昴星 full transmission logic remain open/profile-bound.

## 2. Epistemic split

- Factor formula/action rules: **TRADITIONAL RULE**.
- Engine reproduction and deterministic routing: **COMPUTATIONAL FACT**, conditional on chosen profile.
- Solar longitude and fixed-qi crossings: **ASTRONOMICAL COMPUTATION/FACT** under the modern ephemeris profile.
- Historical provenance claims: **HISTORICAL CLAIM**, witness-scoped.
- Predictive efficacy: **NO EMPIRICAL CLAIM**. No result in this checkpoint establishes causal or predictive validity.

## 3. Validation

`pytest`: **29 passed**.

Checks include:
- legacy Run3404/3804 regression preservation;
- 93/93 Vol.11 action coverage;
- 12/12 historical Jianchu table fixtures;
- factor-registry V3 count = 129, materialized = 75, unresolved = 54;
- corrected 天願 reading is used rather than the rejected transmitted table;
- representative 四廢 / 五墓 / 六合 / 往亡 / 地囊 factor fixtures;
- month-12 三合 conflict warning is not hidden;
- modern fixed-qi Li Chun 2026 boundary regression;
- independent daily Ganzhi fixtures, including HKO Feb-2026 calendar;
- 伏吟 and 八專 worked cases;
- 涉害 remains an explicit blocker when its depth profile is required.

## 4. Failure morphology / safeguards

1. **Witness correction overwrite** — blocked by preserving transmitted + editorial-corrected readings.
2. **Modern astronomy leakage into historical calendar** — blocked by separate profiles and historical-use warning.
3. **Missing factor interpreted as absent** — blocked by 54/129 coverage warning.
4. **三合 table anomaly silently normalized** — blocked by conflict flag.
5. **DLR special-first regression** — remains fixed; 克 precedes no-ke special routing.
6. **Incomplete 涉害 guessed from practitioner tables** — blocked by explicit `BLOCKED_NEEDS_SHEHAI`.
7. **Later 六壬大全 worked rules retrojected into 景祐** — blocked by profile/witness labels.
8. **Regression success confused with predictive validity** — prohibited by release gate.

## 5. Phase-A completion assessment

### CLOSED at checkpoint level
- expanded factor formula substrate;
- modern fixed-qi month resolver;
- partial modern date → month/day state → factors → action evaluation path;
- DLR special no-ke worked profiles;
- regression harness.

### Still OPEN / carry-forward
- 54 factor labels;
- historical Vietnamese annual calendar tables/converter;
- DLR 涉害 depth profile;
- DLR special continuation after 克;
- yin 八專 / 別責 / full 昴星;
- 64課 / 100畢法 full executable corpus;
- historical end-to-end golden cases sufficient for release-grade reconstruction.

**Decision:** close Run4204 as an implementation checkpoint; carry residual blockers in a parallel queue. Do not postpone the already-approved Tử Vi phase indefinitely.

## 6. Next pointer

**Next run: 4205 — Tử Vi Đẩu Số Computational Engine.**

Priority begins with witness/stemma and operator collation, then birth/calendar input profile, natal constructor, dynamic 大限/小限/流年/月/日/時 layers, and golden/wrong-profile tests.

Trạch Nhật/Calendar/DLR residuals continue as a parallel execution queue.
