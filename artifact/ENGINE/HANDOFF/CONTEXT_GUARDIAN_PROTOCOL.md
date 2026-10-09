# Context Guardian Protocol — Mandatory, Persistent

This file is a hard operational contract for every future Khảo Huyền Kinh chat/handoff. It must be copied forward into every FULL handoff and referenced by the boot prompt.

## State machine
`SAFE → CHECKPOINT_DUE → HANDOFF_REQUIRED → HANDOFF_VERIFIED → NEW_CHAT_READY/SAFE`

## Normal checkpoint cadence
- approximately every **300 atomic runs** (upper normal tolerance 300–500 only when context is clearly safe);
- every major phase closure;
- foundational architecture/schema change;
- large source/witness/code/test corpus change;
- user-requested backup/handoff.

## Early HANDOFF_REQUIRED triggers
Do not wait for the nominal cadence when any of these occurs:
- chat/context compaction or explicit context warning;
- earlier run state becomes difficult to retrieve reliably;
- current/next pointer uncertainty;
- a large new phase is about to start after a long chat;
- executable state depends on conversational memory rather than package state;
- source/corpus growth threatens continuity;
- session/runtime transition risk.

## Hard rule while HANDOFF_REQUIRED
Stop opening major new research batches. Freeze current/next pointer and create a **FULL cumulative cold-boot handoff**, never only a delta.

## FULL handoff contents
Authority/hierarchy; self-contained boot prompt; baseline+cumulative knowledge; current architecture; witness/provenance registries; schemas; code/runtime; tests/fixtures; open conflicts/blockers; exact current and next pointer; next queue/long-run roadmap; Context Guardian; Progress Reporting Protocol; manifests/dependency map; SHA-256 manifest; immutable history references.

## Integrity gate
Minimum: `UNZIP → ROOT → BOOT → COMPACT CONTEXT → POINTER → SCHEMAS → CODE → TESTS → CONFLICTS → NEXT QUEUE → CHECKSUMS`.
When runtime permits: ZIP integrity, SHA-256 all entries, JSON/YAML parse, Python compile, full regression from a fresh unzip.
Critical failure => `HANDOFF_INTEGRITY_FAIL`; do not claim safe continuity.

## Acceptance in a new chat
A cold boot must restore hierarchy/authority, epistemic split, exact current/next pointer, phase state, executable coverage, blockers/conflicts, Ziwei and sequence roadmap, continuous multi-batch behavior, Guardian state/rules, and progress-report cadence.

## Never violate
- no reliance on old chat memory as primary recovery;
- no loss of open conflicts;
- no silent canonical promotion;
- no omission of code/tests once executable;
- no major research after HANDOFF_REQUIRED until a verified recovery package exists.
