# RESEARCH CONTINUATION SUMMARY — RUNS 124–1104

Status: research/design candidate only. This summary reconstructs the session research performed after the original Run-123 handoff and before the detailed Run-1105 checkpoint.

## Runs 124–176 — provenance, chronology, early executable structures
- ΔT / historical astronomy: historical charts require timescale + ΔT model + uncertainty envelope; horizon-sensitive outputs can be unstable.
- Ziwei: dedicated scholarship rejects the received 羅洪先序 as secure Luo Hongxian authorship; treat it as edition-layer evidence. 明刊《紫微斗數全書》 at Japan National Archives is a strong physical anchor; Toyo Bunko 《全集》 is catalogued as manuscript/copy. 1581 《捷覽》 is a priority witness. Stemma remains OPEN.
- BaZi: explicit year-pillar Lichun rule securely documented by 《千里命稿》 (1935); earlier genealogy remains open. 節/month structure is older, but must not be conflated with year-boundary proof. Base text vs 眉批/commentary must be separated.
- 三式: 北宋 evidence already groups 遁甲 + 太一 + 六壬 as 三式. Han shipan shows historical continuity of board traditions but is NOT automatically identical to later full algorithms.
- Đại Lục Nhâm: 《景祐六壬神定經》 preserves a high-order 發用 sequence sufficiently detailed to support historical computational reconstruction.
- Qimen: direct witness-level variant forks exist, including 天禽寄宮 and calendar/局 conventions.
- I Ching / casting: notation device and randomization mechanism are separate genealogical questions.
- Benchmark: reproduce-rule first; predictive validity is a separate empirical question.

## Runs 177–254 — DLR rule graph and contextual inference
- DLR architecture separated into construction → 三傳 → 課體 → 畢法/modifiers → 類神/question context → judgement.
- 涉害 requires versioning; actual path-depth and later shortcuts cannot be silently merged.
- 64課 should be modeled as overlapping classifiers rather than one mutually exclusive enum.
- 100畢法 contains meta-rules: question relevance, 類神 fallback, social-role/event-stage scope, and pre/post-event inversion. DLR therefore requires a contextual inference engine, not scalar auspicious/inauspicious scoring.
- Rule operators identified: REQUIRE, PRIORITY, FALLBACK, TIE_BREAK, OVERRIDE, RESCUE/CANCEL, CONTEXT_SCOPE, TEMPORAL_STAGE, VARIANT_FORK, PROVENANCE.
- Qimen: 置閏/超接/拆補 and plate conventions require separate profile fields.
- Ziwei: leap-month rule has direct textual support in a Quanshu-line witness; 四化 collation remains witness-sensitive and OPEN.
- Golden-test backbone defined for DLR branches including 比用/涉害, 昴星, 伏吟, 返吟, 八專, multi-課, 類神 relevance.

## Runs 255–354 — formalization and benchmark readiness
- DLR 64課 and 100畢法 formalization deepened; transcription/collation errors must be distinguished from original rule structure.
- Historical oracle approach: use witness-specific computation as oracle rather than modern practitioner convention.
- Qimen composite profiles confirmed across 統宗 / 旨歸 / 寶鑒 / 法竅 traditions.
- Ziwei physical witness/fingerprint workflow established; exact stemma remains OPEN.
- BaZi: separate Lichun/year boundary, 節/month boundary, 大運 rules, and late-commentary night-Zi rules.
- Nghiệm Huyền Đài: inter-rater reliability must precede predictive benchmarking; probabilistic outputs require calibration/proper scoring.

## Runs 355–434 — weak-lane deepening
- DLR executable rule graph and negative/golden cases matured.
- Qimen school-level algorithm conflicts reinforced.
- 七政四餘: must version ephemeris, coordinate frame, and 四餘 ontology. Modern astronomical substitution is not automatically historical reproduction.
- Taiyi: extant sources contain explicit algorithm reform layers and later interpolation/epoch issues.

## Runs 435–554 — Jyotisha/Jaimini/Tajika/Tibetan/geomancy/Ifá/Vietnam
- Jaimini: critical-edition and commentary problems are material; bind rules to sūtra + commentary + edition.
- Ayanāṃśa is a versioned convention, not a unique astronomical fact.
- Tājika preserves Perso-Arabic → Sanskrit transmission layers; do not flatten as purely indigenous Jyotisha.
- Tibetan astrology/calendar: separate skar/dkar rtsis, nag rtsis, school, epoch, constants and almanac witness.
- Arabic/Latin geomancy: finite construction core, but correspondence/interpretation varies by transmission lineage.
- Ifá: 256 Odù is finite structure; ese interpretation corpus is open/growing.
- Vietnam: historical calendar reconstruction needs jurisdiction-specific regimes and witnessed almanacs.

## Runs 555–704 — Feng Shui, Tibetan, geomancy, Ifá, implementation
- Feng Shui: separate 形勢 / 理氣 / 三合 / 三元 and historical genealogy; classical attributions are frequently editorial/traditional rather than secure authorship.
- Tibetan calendar profiles became machine-readable candidates.
- Arabic geomancy manuscript corpus can support witness-based construction profiles.
- Ifá requires open interpretation corpus model.
- DLR/Qimen/Ziwei implementation corpus matured; construction can be more closed than interpretation.

## Runs 705–904 — architecture hardening
- METHOD_EXECUTABLE_SPEC_V2 established: witness → input/calendar → construction → classification → interpretation → timing → uncertainty → evidence.
- INTERPRETATION_CLOSURE_LEVEL and later METHOD_CLOSURE_MATRIX: closure is multi-axis, not one label per method.
- HISTORICAL_ORACLE_CONTRACT: reproducing a historical witness is distinct from choosing a modern operational default.
- METHOD_DEPENDENCY_GRAPH: cross-method adjudication must account for shared genealogy/rules; no simple majority vote.
- UNCERTAINTY_PROPAGATION_GRAPH: uncertainty in time/calendar/ΔT/ephemeris propagates to outputs.

## Runs 905–1104 — implementation/failure morphology continuation
- DLR/Qimen/Ziwei/BaZi/Qizheng/Taiyi/Ifá/Vietnam findings reinforced rather than overturning architecture.
- Qizheng: historical astronomical ontology can drift; period-specific model profile required.
- Taiyi: algorithm evolution is explicit within source traditions.
- Vietnamese Hán-Nôm calendrical witnesses support a dedicated historical calendar oracle.
- Benchmark order remains: rule reproducibility → inter-rater → prospective test → calibration/discrimination → dependency-aware aggregation.

## Major NKC candidates accumulated in Runs 124–1104
TEXT_LAYER_PROVENANCE; ATTRIBUTION_INTEGRITY; ASTRONOMICAL_MODEL_PROFILE; CELESTIAL_COORDINATE_PROFILE; EPHEMERIS_PROVENANCE; FOUR_SURPLUS_DEFINITION_PROFILE; Ayanamsha model versioning; BIRTH_TIME_UNCERTAINTY_ENVELOPE; PROFILE_STABILITY_VECTOR; DLR layered execution model; DLR_SHEHAI_VARIANT_PROFILE; DLR_CONTEXT_GATING; DLR_RULE_OPERATOR_TYPES; DLR_EXECUTION_ORACLE; QIMEN_VARIANT_PROFILE; QIMEN_COMPOSITE_PROFILE; QIMEN_CALENDAR_PROFILE; QIMEN_PLATE_PROFILE; ZIWEI_SIHUA_WITNESS_COLLATION; ZIWEI_WITNESS_COLLATION; TAIYI_ALGORITHM_LAYER_PROFILE; TAIYI_EPOCH_PROFILE; JAIMINI_TEXTUAL_PROFILE; TAJIKA_TRANSMISSION_LAYER; TIBETAN_CALENDAR_PROFILE; GEOMANCY_WITNESS_PROFILE; IFA_OPEN_CORPUS_MODEL; VIETNAMESE_CALENDAR_REGIME; BENCHMARK_CALIBRATION_PROTOCOL; METHOD_EXECUTABLE_SPEC_V2; HISTORICAL_ORACLE_CONTRACT; METHOD_DEPENDENCY_GRAPH; UNCERTAINTY_PROPAGATION_GRAPH.

No candidate above was automatically promoted into canonical Huyền Cơ Giới.
