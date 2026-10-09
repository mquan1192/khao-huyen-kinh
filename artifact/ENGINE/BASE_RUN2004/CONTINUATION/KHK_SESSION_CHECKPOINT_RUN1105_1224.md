# Khảo Huyền Kinh — Session Research Checkpoint

Research state: through Run 1224
Canonical status: research/design only; no auto-promotion.

## Run ranges

### 1105–1124 — Context gating across DLR and Liuyao
- DLR 畢法 97–100: question relevance, class-significator fallback, subject/social-role scope, pre/post-event inversion.
- Liuyao 增刪卜易: near vs chronic illness can invert interpretation of 空/六沖; dynamic 月破/動空; recast permitted under stated protocol.
- Finding: current scalar `context:` in RULE_SCHEMA is under-specified.

### 1125–1144 — BaZi lens separation and text layers
- 淵海子平 神趣八法 forms a distinct analytic family.
- 子平真詮評注 includes later 徐樂吾 explanatory layer; do not merge later five-way 取用 taxonomy with original text by default.
- 滴天髓闡微 separates 原注 / 任氏 commentary layers.
- Finding: analytical lens and textual layer must be first-class profile fields.

### 1145–1164 — Open vs closed corpora
- Ifá: 256 Odù closed structural inventory, ese verse corpus open/growing.
- Arabic geomancy: finite figure/tableau construction, but manuscript/transmission and interpretation vary.
- Tarot/Lenormand: object/deck genealogy differs from later divinatory protocol and branding genealogy.
- Finding: one-dimensional method-closure flag is inadequate.

### 1165–1184 — Vietnamese witness network
- VHb.144 Hoàng kim sách phú / 斷野鶴卜 is a damaged 92-page manuscript with Nôm and multiple divination topics.
- Ziwei catalog contains many distinct witnesses; VHb.165 `Tử vi số` is mixed omen/ritual material, demonstrating title-family false-positive risk.
- Historical Vietnamese calendar witnesses support jurisdiction/versioned calendar regimes.
- Finding: catalog title cannot be used as computational-family identity.

### 1185–1204 — Digital critical apparatus and provenance architecture
- TEI critical apparatus explicitly models witnesses, lemma/readings, groups of variant readings.
- W3C PROV separates entities, activities, agents for provenance.
- Finding: KHK should separate witness apparatus from extracted executable rules rather than flatten variants into rule records.

### 1205–1224 — Benchmark and cross-method architecture
- Reliability must precede predictive evaluation; probabilistic outputs require calibration/proper scores.
- Ensemble/multi-method combination must consider dependence/correlation, not simple majority vote.
- Architecture synthesis validated across DLR, Liuyao, BaZi, Ifá, geomancy, Tarot/Lenormand, Vietnamese witnesses.

## Major NEW_KNOWLEDGE_CANDIDATE architecture changes

### KHK-CONTEXT-PROFILE
Replace scalar `context:` with structured object, minimally:
- question_type
- subject_role
- temporal_state
- event_stage
- action_state
- recast_policy
- relevance_gate
- excluded_scope
- contextual_overrides

### KHK-METHOD-CLOSURE-MATRIX
Independent axes:
- textual_closure: STABLE | VARIANT | OPEN
- construction_closure: DETERMINISTIC_PROFILE | STOCHASTIC_PROTOCOL | UNDERDETERMINED
- classification_closure: FINITE | EXTENSIBLE | OPEN
- interpretation_closure: FINITE_RULE | WITNESS_VERSIONED | OPEN_CORPUS
- protocol_closure: FIXED | PROFILE_BOUND | PRACTITIONER_BOUND

### KHK-WITNESS-APPARATUS-LAYER
Data flow:
WORK -> WITNESS -> PASSAGE -> READING/VARIANT -> RULE_EXTRACTION -> OPERATIONAL_PROFILE
Do not directly collapse witness variants into a single canonical rule.

Status: NKC candidates only. Not canonical.
