# Integrity Report — Run8654

- package state: HANDOFF_VERIFIED
- through run: 8654 candidate
- numeric next pointer: 8655; continuation WAIT_REPLAN
- preverify ZIP integrity: PASS
- preverify SHA-256: 813/813 PASS
- JSON parse: 94 files PASS
- YAML parse: 95 files PASS
- Python compile: 209 source files PASS
- fresh-unzip isolated-suite regression: 1101/1101 PASS across 91 suites
- runner contract: execute each suite from its own VALIDATION directory with pytest plugin autoload disabled; preserves legacy local-path assumptions and avoids cross-suite import/cache collision.
- final checksum manifest regenerated after final-sign metadata and cache cleanup.
