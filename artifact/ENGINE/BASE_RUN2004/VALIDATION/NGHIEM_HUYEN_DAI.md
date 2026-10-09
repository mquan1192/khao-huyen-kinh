# Nghiệm Huyền Đài — Benchmark Framework

15 layers:
1. Source Fidelity
2. Calculation Fidelity
3. Golden-Case Accuracy
4. Interpreter Agreement
5. Blind Discrimination
6. Forecast Accuracy
7. Calibration
8. Timing Precision
9. Input Sensitivity
10. Profile Sensitivity
11. Wrong-Profile Control
12. Cross-Method Comparison
13. Cross-School Comparison
14. Replication
15. Decision Utility

Do not score only hit rate.
Possible metrics:
accuracy, precision, recall, specificity, calibration curve, Brier score,
log score, timing error, decision utility.

Critical protocol:
input frozen → forecast sealed/timestamped → no outcome leakage → outcome occurs → scoring.

Retrospective fit is hypothesis-generation evidence, not prospective prediction evidence.
