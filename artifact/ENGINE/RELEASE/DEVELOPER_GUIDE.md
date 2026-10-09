# Developer / Admin Guide

## Architecture
Release path: intent → release API → capability/profile gate → evidence-bound operator → claim firewall → output envelope.

## Evidence chain
`WORK → WITNESS → PASSAGE → READING/VARIANT → RULE_EXTRACTION → OPERATIONAL_PROFILE → CODE/SCHEMA → FIXTURE → CAPABILITY`.

## Adding a source/profile/operator
1. register work+witness+passage provenance;
2. preserve transcription/interpretation split;
3. create named profile;
4. implement operator only where rule body is reconstructable;
5. add positive, negative, boundary, conflict and missing-input fixtures as appropriate;
6. update capability matrix without silently promoting canonical knowledge.

## Test runners
Generic root runner excludes the two historical special suites. Run `CURRENT_RUN4304/VALIDATION` and `CURRENT_RUN4354/VALIDATION` from their own cwd to preserve accepted relative-import contracts.

## Upgrade/Rollback
See `RELEASE/ROLLBACK_GUIDE.md`; never mutate an accepted package in place.
