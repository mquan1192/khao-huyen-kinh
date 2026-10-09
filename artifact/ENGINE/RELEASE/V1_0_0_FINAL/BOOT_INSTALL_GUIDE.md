# V1.0.0 FINAL Boot / Install Guide

1. Verify the release checksum manifest.
2. Read `START_HERE.md` and `RELEASE/CURRENT_RELEASE_POINTER.yaml`.
3. Read `RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml` and `KNOWN_LIMITATIONS.md`.
4. Use `RELEASE_RUNTIME/public_api.py` for the stable v1 public contract.
5. Supply a named profile whenever the capability state is profile-specific.
6. Treat disabled/source-blocked paths as unavailable; do not infer missing formulas or tables.
7. Predictive/empirical claims remain forbidden while empirical state is `NO_RELIABLE_BASIS_NO_REAL_DATASET`.
