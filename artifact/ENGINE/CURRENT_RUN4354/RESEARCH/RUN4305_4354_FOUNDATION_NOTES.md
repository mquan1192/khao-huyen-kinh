# Run4305–4354 Foundation Notes — Candidate

Status: `NEW_KNOWLEDGE_CANDIDATE`.

## Ziwei birth-input boundary
The accessible Quanshu Vol.2 transcription explicitly computes 命/身 from lunar birth month and double-hour and states a leap-month-as-following-month rule for that operator. It does **not**, by itself, establish a universal civil-time-to-lunisolar converter or a universal Ziwei civil-day rollover rule.

Therefore Run4305 introduces a strict boundary:
`CIVIL DATETIME METADATA -> CALENDAR RESOLVER PROFILE -> RESOLVED LUNAR/GANZHI STATE -> ZIWEI OPERATOR`.
If the calendar resolver is unverified/blocked, current natal computation is blocked/preliminary rather than silently guessed.

Source lead: https://zh.wikisource.org/zh-hant/紫微斗數全書/卷二

## Sequence validation architecture
Time-series evaluation must preserve chronology. Rolling-origin evaluation trains only on observations that precede each test observation; this directly motivates `rolling_origin_splits()` and the no-future-data invariant.

Source: Hyndman & Athanasopoulos, Forecasting: Principles and Practice, §5.10: https://otexts.com/fpp3/tscv.html

Searching many patterns/strategies inflates apparent historical performance. A trial ledger is therefore mandatory before aggressive feature/method search. The ledger counts rejected and negative trials as well as survivors. Metric-specific corrections remain separate.

Supporting research: Bailey & López de Prado (2014), Deflated Sharpe Ratio / selection bias and backtest overfitting: https://papers.ssrn.com/sol3/papers.cfm?abstract_id=2460551

## Architectural decisions
1. Route process type conservatively: `UNKNOWN` unless declared or demonstrated by stronger tests.
2. Symbolic methods plug in through versioned/profiled adapters.
3. Raw symbolic scores cannot be named probabilities without empirical calibration.
4. Method ablation compares numerical-only vs numerical+each symbolic/cycle method vs full ensemble.
5. Candidate generation comes later; foundation first guarantees provenance, chronology and trial accounting.
