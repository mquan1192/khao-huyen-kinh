# INTEGRITY REPORT — FULL HANDOFF RUN4554

## Pre-package validation
- JSON parse: **12 files PASS**
- YAML parse: **52 files PASS**
- Python source compile: **40 files PASS**
- Run4204 regression: **29/29 PASS**
- Run4304 Ziwei candidate: **8/8 PASS**
- Run4354 foundation: **10/10 PASS**
- Run4404 natal-core/sequence: **11/11 PASS**
- Run4454 auxiliary/Sihua/adapter: **13/13 PASS**
- Run4504 dynamic/null/fusion: **11/11 PASS**
- Run4554 integration closure: **8/8 PASS**
- Total regression: **90/90 PASS**

## Runner contract note
Run4304 and Run4354 legacy tests use relative `../ZIWEI` / `../SEQUENCE` imports and must be executed from their own `VALIDATION/` directories. A single root-level pytest collection without this runner environment can produce import-collection errors even when the suites pass. This is a packaging/runner constraint, not a logic failure.

## Meaning of PASS
PASS establishes deterministic software/profile reproduction and handoff integrity only. It does **not** establish historical identity, divinatory validity, statistical predictive power, or empirical efficacy.

## Finalization order
Tests → cache cleanup → metadata/report finalization → SHA-256 manifest → checksum verification → ZIP creation → ZIP integrity → fresh-unzip acceptance test.

## Fresh-unzip preverification
- preliminary ZIP integrity: **PASS**
- preliminary fresh-unzip checksum verification: **233/233 PASS**
- preliminary fresh-unzip regression: **90/90 PASS**
- only root verification metadata is changed after this preverification; final package is then checksummed and ZIP-integrity/checksum reverified.
