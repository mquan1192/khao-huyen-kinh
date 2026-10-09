# Tian-Cai / Tian-Shou source-layer hardening — Run8755–8804

## Findings
1. The public Jielan contents evidence contains the heading `安天才天壽台輔封誥星訣`, but the 1581 rule-body passage remains unavailable in the acquired evidence. A heading is not an operator body.
2. Multiple modern transmitted rule pages give the same Tian-Cai/Tian-Shou construction: Tian-Cai starts from 命宮 with 子 as zero and proceeds forward to the birth-year branch; Tian-Shou analogously starts from 身宮.
3. Current iztro source implements `soulIndex + year_branch_index` and `bodyIndex + year_branch_index`, computationally consistent with that modern received rule under the package's branch-index convention.
4. This agreement is **not** evidence that the modern rule text is identical to, descended directly from, or faithfully transcribed from the 1581 Jielan passage.

## Adjudication
- Modern received profile: `RESOLVED_WITHIN_RECEIVED_PROFILE`.
- Current iztro code profile: `RESOLVED_WITHIN_MODERN_PROFILE`.
- 1581 Jielan semantics: `BLOCKED_PRIMARY_PASSAGE`.
- Historical identity: `NOT_ESTABLISHED`.

## Failure morphology prevented
- TOC-title inflation: treating a heading as proof of the contained formula.
- Back-projection: projecting a modern implementation into a sixteenth-century witness.
- Shared-formula identity: treating computational agreement as proof of textual/historical identity.
