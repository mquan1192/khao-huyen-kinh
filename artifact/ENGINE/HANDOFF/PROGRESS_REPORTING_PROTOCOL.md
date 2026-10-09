# Progress Reporting Protocol — Mandatory, Persistent

This file is copied forward into every FULL handoff and referenced by every boot prompt.

## Purpose
Long research runs must remain observable to the user without flooding the chat or consuming context on low-level logs.

## Cadence
- report a short checkpoint after roughly **one macro-batch (~50 atomic runs)**;
- report immediately on a material source conflict, integrity/test failure, or architecture change;
- report a cycle summary around every **~300 atomic runs** and before/after FULL handoff verification.

## Default macro-batch update format
`RunXXXX — N/N PASS | material finding/conflict | Next: RunYYYY`
Use 1–3 concise sentences. Do not dump raw research logs unless audit is requested.

## Failure reporting
Distinguish explicitly:
- LOGIC/IMPLEMENTATION FAILURE;
- TEST EXPECTATION/FIXTURE FAILURE;
- RUNNER/ENVIRONMENT FAILURE;
- SOURCE/WITNESS CONFLICT;
- HANDOFF INTEGRITY FAILURE.
Never count a failed or unrun test as PASS.

## User interruption
The user may steer or interrupt at any time. Resume from the exact persisted pointer rather than repeating already-closed work.

## Long-run behavior
Normal batches proceed automatically without routine confirmation. Interrupt only for foundational conflict, blocking primary-witness conflict, unresolved integrity failure, requested canonical change, or Context Guardian handoff requirement.
