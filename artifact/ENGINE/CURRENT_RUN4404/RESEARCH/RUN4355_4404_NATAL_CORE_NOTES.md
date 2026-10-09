# Run4355–4404 — Ziwei Natal Core Notes (Candidate)

## Source-derived construction
Accessible 《紫微斗數全書》卷二 transcription gives:
- 五行局 seed diagrams for 紫微 placement by lunar day;
- `安南北斗諸星訣`, sufficient to encode the six-star 紫微 chain and eight-star 天府 chain as relative offsets;
- `安天府圖`, stating 紫府同宮 in 寅/申 and paired placement elsewhere, with explicit example 紫居丑→府居卯.

## Raw/transcription conflict retained
The accessible 木三局 diagram has a structural defect: the 寅 cell visually yields 初三/初九 while 辰 already includes 初九; 初五 is absent. Later table witnesses independently give 木三局 初五=寅. Therefore:
- archival RAW profile stays non-executable at the ambiguous cell;
- executable candidate is explicitly named RECONSTRUCTED_CROSSCHECK;
- no claim of scan verification is made.

## Computational closure
The candidate engine now executes:
`five_element_bureau + lunar_day -> 紫微 -> 天府 -> 十四主星`.
This is a construction engine only; interpretation/event forecasting remains out of scope.
