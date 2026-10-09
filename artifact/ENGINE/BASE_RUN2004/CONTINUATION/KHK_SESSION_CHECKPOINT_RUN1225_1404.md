# Khảo Huyền Kinh — Session Research Checkpoint

Research state: through Run 1404
Canonical status: research/design only; no auto-promotion.

## 1225–1254 — Vietnamese calendar witness network
- Bách trúng kinh A.2873: mixed woodblock + manuscript witness; 1624–1785 coverage with philological study.
- Lịch đại niên kỷ bách trúng kinh A.1237: composite handwritten witness, later compilation, requires correction apparatus; not equal in witness authority to A.2873.
- Khâm định vạn niên thư: long-range Nguyễn calendar witness identified in Hán Nôm scholarship.
- Historical comparisons report multiple Việt–China calendar divergences in Lê–Trịnh period.
- Finding: historical Vietnam reconstruction must prefer jurisdiction-specific witnessed calendars over generic Chinese-calendar back-calculation when witness exists.

## 1255–1284 — Tibetan calendar profiles
- Phugpa and Tsurphu share important mean-motion constants but differ in epoch values; calendar structure can differ even when core motion functions are similar.
- Tsurphu practice may expose karaṇa vs siddhānta solar longitude without changing intercalation/day structure.
- skar rtsis / dkar rtsis / nag rtsis classification remains historically layered; avoid simple “white=Indian / black=Chinese” flattening without source-specific terminology.
- Finding: TIBETAN_CALENDAR_PROFILE must separate epoch, mean-motion constants, correction system, longitude convention, school, and almanac witness.

## 1285–1314 — 七政四餘 ontology/history
- Academic history confirms multiple versions/meanings of the four surpluses entered China through different transmission channels and changed meaning over time.
- Ming sources operationalize 紫氣, 月孛, 羅睺, 計都 with distinct modeled motions; later New-Method astronomy redefines or rejects parts of this ontology.
- Finding: FOUR_SURPLUS_DEFINITION_PROFILE and ASTRONOMICAL_MODEL_PROFILE remain necessary; “modern ephemeris substitution” is not historical reproduction.

## 1315–1344 — Taiyi algorithm layers
- 太乙金鏡式經 explicitly contains authorial reform statements (“臣今別立新術”) and alternative methods against earlier authorities.
- Siku tradition flags post-Tang interpolation/extension and criticizes 太乙統宗寶鑑 epoch arithmetic.
- Finding: Taiyi rules require algorithm-layer provenance and epoch/version isolation; cannot merge all formulas attributed to one work into one canonical calculator.

## 1345–1374 — Arabic geomancy witness/protocol
- al-Zanāti corpus has manuscript-attribution complexity; printed Cairo collections aggregate heterogeneous works.
- Named taskīn arrangements are interpretation-stage structures and may vary by lineage.
- Manuscript/manual evidence confirms finite figure construction but practice-oriented interpretation algorithms vary across witnesses.
- Finding: GEOMANCY_WITNESS_PROFILE must separate figure-generation core, tableau derivation, taskīn/order, question protocol, and interpretive corpus.

## 1375–1404 — Feng Shui/Jaimini provenance stress tests
- Siku abstract for 葬書 explicitly doubts direct Guo Pu authorship; transmitted editions differ substantially in chapter structure.
- 清史稿 presentation of Jiang Dahong documents active correction/rejection of competing geomantic lineages; lineage claims are themselves historical assertions, not neutral taxonomy.
- 青囊奧語 attribution and commentary layers are unstable; modern source metadata should not be treated as secure authorship.
- Jaimini Upadeśa-sūtra critical-edition work uses 15 manuscripts and reports significant textual/commentarial problems; rule extraction must bind to edition/commentary witness.
- Finding: existing WITNESS_APPARATUS_LAYER is validated across Chinese geomancy and Jaimini; no new architecture change required.

## Status
- No blocker.
- No major architecture change beyond previously registered NKCs.
- Continue existing: CONTEXT_PROFILE, METHOD_CLOSURE_MATRIX, WITNESS_APPARATUS_LAYER, COMPUTATION/ONTOLOGY/VARIANT profiles, benchmark reliability-first architecture.
