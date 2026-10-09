# Integrity Report — Run8354

- package state: HANDOFF_VERIFIED
- through run: 8354 candidate
- next run: 8355
- preverify ZIP integrity: PASS
- preverify SHA-256: 846/846 PASS
- JSON parse: 88 files PASS
- YAML parse: 95 files PASS
- Python compile: 197 source files PASS
- fresh-unzip isolated-suite regression: 1029/1029 PASS across 85 test files
- runner contract: each suite executed from its own VALIDATION directory with pytest plugin autoload disabled; this preserves legacy local-path assumptions in Run4304/4354 and avoids cross-suite import/cache collisions.
- final checksum manifest is regenerated after final-sign metadata and cache cleanup; final ZIP must be re-unzipped and rechecked before release.
