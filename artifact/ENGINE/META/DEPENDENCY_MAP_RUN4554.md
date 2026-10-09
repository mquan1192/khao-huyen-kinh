# DEPENDENCY MAP — RUN4554 FULL HANDOFF

`BASE_RUN2004 → LAYERS/RUN3004 → CURRENT_RUN4204 → CURRENT_RUN4304 → CURRENT_RUN4354 → CURRENT_RUN4404 → CURRENT_RUN4454 → CURRENT_RUN4504 → CURRENT_RUN4554`

## Key executable dependencies
- `CURRENT_RUN4404/ZIWEI/ziwei_natal_core.py` consumes the candidate birth/profile operators developed earlier and supplies seed/Tianfu/14-main-star placement.
- `CURRENT_RUN4454/ZIWEI/ziwei_auxiliary.py` adds selected auxiliary stars and witness/profile-separated 四化.
- `CURRENT_RUN4504/ZIWEI/ziwei_dynamic.py` is deliberately separate from natal state; later/common 大限 schedule is not silently merged with direct Quanshu wording.
- `CURRENT_RUN4554/ZIWEI/natal_chart_engine.py` integrates Run4304/4354/4404/4454 under explicit calendar/profile guards.
- Sequence Engine remains method-agnostic: symbolic methods connect through adapters, not through hardcoded predictive assumptions.
- `CURRENT_RUN4554/SEQUENCE/synthetic_benchmark.py` validates software wiring only.

## Boot dependency rule
Normal cold boot reads cumulative compact state first, then baseline/inherited architecture, then current layers in ascending run order. `HISTORY/*.zip` is immutable audit material and need not be preloaded unless reconstructing provenance/history.
