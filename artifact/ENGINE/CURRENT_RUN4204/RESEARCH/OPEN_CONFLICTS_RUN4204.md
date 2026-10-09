# Open Conflicts — Run 4204 audit

No baseline conflict is silently closed. Statuses below are research-state labels, not canonical changes.

| # | Baseline conflict | Run4204 status | Note |
|---|---|---|---|
|1|五行精紀 Dayun 十月/十二月|NARROWED_VARIANT_CONFIRMED|Both readings have been observed in transmitted/digitized witnesses; retain witness variant rather than normalize.| 
|2|Ziwei Quanshu/Quanji/Jielan stemma|OPEN_PRIORITY_RUN4205|Becomes a core dependency of the Ziwei computational phase.| 
|3|Earliest physical Quanshu witness|OPEN_PRIORITY_RUN4205|Must be resolved/bounded before construction rules are treated as witness-stable.| 
|4|Toyo Bunko Ziwei Quanji metadata conflict|NARROWED|Repository manuscript/copy metadata has higher provenance weight than secondary printer descriptions; exact stemmatic role remains open.| 
|5|Luo Hongxian preface dating/forgery|OPEN|Authorship critique does not by itself date the composition/forgery.| 
|6|BaZi Lichun year-pillar pre-20c origin|OPEN|Early-20c rule is secure; earlier genealogy remains unproven.| 
|7|Dongzhi year-boundary genealogy|OPEN|No silent harmonization with Lichun profiles.| 
|8|Qimen 飛盤/轉盤/拆補/置閏/陰盤 genealogy|NARROWED_PROFILE_REQUIRED|Operational architecture now mandates witness+epoch profile, but genealogy remains open.| 
|9|Jaimini 7/8 Chara-karaka genealogy|OPEN_LOW_PRIORITY|Outside current execution-critical lane.| 
|10|Feng Shui modern taxonomy vs historical genealogy|NARROWED_PROFILE_REQUIRED|Form/Liqi and school/witness genealogy separated; historical mapping remains incomplete.| 
|11|Vietnamese manuscript scans unavailable|NARROWED_NOT_CLOSED|Some official-calendar witnesses/scans are available, but annual corpus coverage remains insufficient for historical conversion.| 
|12|Taiyi accumulated-year consistency|PARTIAL_REPRODUCTION_REQUIRED|Epoch/algorithm profile architecture exists; computational reproduction remains queued.| 
|13|七政四餘 under-researched|OPEN_MAJOR_LANE|Still intentionally incomplete.| 

## New implementation conflicts / blockers

1. `XJBF_V6_SANHE_MONTH12`: surfaced 卷六 table gives 十二月「丑巳」 while the immediately stated principle says each selector should combine with 月建 to form the 三合 group. For 丑 month, that principle implies 巳/酉. Run4204 preserves this as an explicit text-table conflict; derived executable profile uses the stated principle and emits a warning.
2. `DLR_SHEHAI_DEPTH_PROFILE`: 景祐 gives choose the deeper 涉害 and tie precedence, but the complete depth-count construction procedure is not yet closed from a primary witness. Engine blocks rather than guesses.
3. `DLR_SPECIAL_AFTER_KE`: 伏吟/返吟 with 克 correctly route 克 before special logic, but continuation 三傳 after initial use remains profile-sensitive and not fully materialized.
4. `DLR_BAZHUAN_YIN_VARIANT`: Run4204 materializes a later-witness yang 八專 worked profile; yin and variant end-transmission profiles remain open.
5. `VN_HISTORICAL_CALENDAR_CONVERSION`: regime/witness routing exists, but annual tables/reconstruction are insufficient for a general Gregorian ↔ historical Vietnamese calendar converter.
6. `XJBF_UNMATERIALIZED_FACTORS`: 54/129 factor labels remain non-executable; absence from generated factor set cannot be treated as absence in the tradition.
