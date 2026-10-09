# Implementation Report — Ziwei Phase B Candidate — Run4205–4304

## Result
Two initial macro-batches completed at candidate level: witness/stemma anchoring and operator collation/executable substrate.

## Research closures
- Jielan 1581 bibliographic anchor strengthened.
- Ming printed Quanshu physical/repository anchor strengthened.
- Quanji manuscript-object distinction preserved.
- Four-Transformation profile conflict explicitly modeled rather than normalized.

## Executable additions
`ziwei_core.py` currently supports candidate-profile computation for:
- 命宮 / 身宮 from lunar month/hour under explicit profile;
- 十二宮 labels;
- Five-Tiger stem assignment;
- 60-Jiazi Nayin → Five-Element Bureau;
- source-profile 四化 with conflict warnings/guards;
- 文昌/文曲, 左輔/右弼, 祿存, 擎羊/陀羅, 天馬;
- 大限 direction and 小限 start/direction.

Complete 紫微/天府 seed placement and full 14-main-star construction remain blocked on better witness/table collation.

## Validation
- inherited Run4204: 29 tests PASS;
- Run4304 Ziwei candidate: 8 tests PASS;
- these prove software/profile reproduction only, not empirical predictive efficacy.

## Next
Run4305 starts birth/calendar input profile and Generic Sequence Engine foundation in parallel.
