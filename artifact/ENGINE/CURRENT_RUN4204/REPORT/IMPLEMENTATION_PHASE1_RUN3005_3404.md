# KHẢO HUYỀN KINH — IMPLEMENTATION PHASE 1 / RUNS 3005–3404 CANDIDATE

Status: RESEARCH/IMPLEMENTATION CANDIDATE — NOT CANONICAL.

## Scope
Materialize the first runnable substrate after Run 3004. This package deliberately prefers partial executable truth over false completeness.

## Atomic run grouping
- 3005–3044: V2 data-contract stabilization + source registry.
- 3045–3144: 協紀辨方書 action taxonomy materialization (67/37/60) and source-preserving alias graph.
- 3145–3244: priority 宜/忌 action rule pack + 卷10 adjudication/publication operators.
- 3245–3324: Vietnam historical calendar regime router and jurisdiction failure guards.
- 3325–3384: 景祐六壬神定經 九宗門 branch-selector materialization.
- 3385–3404: regression tests, failure injection, integrity audit, next-phase gate.

## What is now actually executable
1. Validate the exact 67 / 37 / 60 source list counts.
2. Query 19 source-bound Trạch Nhật action rule records and match supplied active factors to raw 宜/忌.
3. Apply the six-level 協紀 adjudication outcome table **when** a validated balance class is supplied. The package does not fake factor-strength classification.
4. Route selected Vietnamese historical year+jurisdiction inputs to a calendar-regime profile; it intentionally refuses unresolved generic 'Vietnam' input.
5. Route precomputed DLR 四課 features through the main 景祐 branch decision logic and block when 比用/涉害 data is missing.

## Not yet executable
- Gregorian/date → shensha/factor calculation for 協紀.
- Complete all-action Volume 11 rule materialization.
- Automatic classification of a day into the six 協紀 strength/adjudication levels.
- Vietnam historical lunar-date conversion/new-moon/intercalary tables.
- DLR 天地盤/月將/四課 construction and 涉害-depth computation.
- DLR 64課 / 100畢法 full corpus.

## Architecture assessment
The implementation phase confirms the Run-3004 diagnosis: the architecture is usable, but upstream calendar/factor construction is the main engineering dependency. Source-preserving refusal states (MISSING_RULE / UNRESOLVED / BLOCKED_NEEDS_*) are now first-class outputs.

## Next pointer
Run 3405. Recommended next: expand 協紀 factor-generation + full Volume-11 extraction in parallel with Vietnam historical calendar table acquisition; then implement DLR 四課/涉害.
