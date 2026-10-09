# Known Issues — Khảo Huyền Kinh V0.26.0-RC1

This RC is intentionally bounded. The items below are visible constraints, not hidden capabilities.

## External debts still open

1. **Historical calendar table bytes** — historical Vietnamese calendar conversion remains disabled until primary table bytes and boundary witnesses are verified.
2. **Jielan 1581 direct primary witness** — Jielan-specific Ziwei claims that depend on that witness remain blocked.
3. **Full Trạch Nhật 60-day hour table** — only the verified bounded subset is source-backed; anomalous/missing cells are never interpolated.
4. **San He full advisory** — bounded classification is available; full site-facing advisory remains blocked by profile/source conflict.
5. **Xuan Kong full grid** — temporal semantics are available, but epoch/year-router/flying-star operator closure is incomplete.
6. **Real immutable Sequence dataset** — computational infrastructure exists, but empirical/predictive claims remain blocked.

## Operational caveats

- **RC, not stable:** use for controlled real-world trials and log defects/gaps.
- **Historical release files inside ENGINE are archive/audit only:** the wrapper `CURRENT_RELEASE_POINTER.yaml` is authoritative for this RC.
- **Special runner contract:** historical Run4304/Run4354 suites require their documented working directory. Arbitrary cwd can cause false import failures.
- **Privacy:** prefer privacy-minimized traces; do not persist raw personal/sensitive fields by default.
- **Evidence intake:** new source != executable operator. New evidence must pass provenance/source/operator review.
- **No canonical promotion:** this standalone RC does not change Huyền Cơ Giới or sibling artifacts.
