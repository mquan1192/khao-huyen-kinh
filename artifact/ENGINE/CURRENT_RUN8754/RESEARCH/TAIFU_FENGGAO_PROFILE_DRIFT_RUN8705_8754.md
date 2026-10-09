# Run8705–8754 — 台輔 / 封誥 profile drift and semantic signatures

Status: NEW_KNOWLEDGE_CANDIDATE.

## Qualified received-text profile
The current Wikisource transcription of 《紫微斗數全書》卷二 gives 台輔 from 午, forward by birth hour, and 封誥 from 寅, forward by birth hour. This remains a controlled transcription profile, not proof of the 1581 Jielan reading.

## Modern implementation drift
The public iztro learning documentation states 封誥 from 寅 with reverse counting, while current `src/star/location.ts` computes both 台輔 and 封誥 by adding the time index. npm currently reports iztro 2.6.1. Therefore `MODERN_IZTRO_FENGGAO` must no longer be treated as one timeless profile: documentation and current code are separate vintages/evidence objects.

## Computational sensitivity
For 封誥 starting at 寅, forward and reverse rules coincide only at hour offsets 0 and 6; they differ for 10 of 12 birth-hour indices. A wrong-profile selection is therefore materially detectable rather than a cosmetic label difference.

## Historical discipline
Modern code/doc drift does not adjudicate the Jielan witness. Jielan remains BLOCKED_PRIMARY_PASSAGE until passage/facsimile evidence is acquired.
