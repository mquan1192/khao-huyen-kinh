from __future__ import annotations
from copy import deepcopy
from hashlib import sha256
import json

KNOWN_DEBTS = {
    'CALENDAR_TABLE_BYTES': 'BLOCKED_EXTERNAL_EVIDENCE',
    'JIELAN_1581_DIRECT_PRIMARY': 'BLOCKED_EXTERNAL_EVIDENCE',
    'TRACH_NHAT_FULL_60_DAY_HOUR_TABLE': 'PARTIAL_EXACT_GLYPH_QA_PENDING',
    'SAN_HE_EXECUTABLE_PROFILE': 'PARTIAL_BOUNDED_CLASSIFIER_ONLY',
    'XUAN_KONG_EPOCH_FLYING_STAR': 'PARTIAL_TEMPORAL_SEMANTICS_ONLY',
    'REAL_IMMUTABLE_SEQUENCE_DATASET': 'BLOCKED_EXTERNAL_DATASET',
}

SOURCE_CLASSES = {
    'DIRECT_PRIMARY_FACSIMILE',
    'DIRECT_REPOSITORY_BYTES',
    'REAL_IMMUTABLE_DATASET',
    'DERIVATIVE_FACSIMILE',
    'TRANSCRIPTION',
    'CATALOG_RECORD',
    'COMMUNITY_REPORT',
}

STRONG_REVIEW_CLASSES = {
    'DIRECT_PRIMARY_FACSIMILE',
    'DIRECT_REPOSITORY_BYTES',
    'REAL_IMMUTABLE_DATASET',
}

HEX = set('0123456789abcdef')


def _valid_hash(s: object) -> bool:
    return isinstance(s, str) and len(s) == 64 and set(s.lower()) <= HEX


def fingerprint(candidate: dict) -> str:
    payload = json.dumps(candidate, ensure_ascii=False, sort_keys=True, separators=(',', ':'))
    return sha256(payload.encode('utf-8')).hexdigest()


def intake(candidate: dict) -> dict:
    """Classify new external evidence without mutating debt/capability authority.

    Intake is intentionally non-promotional. Even strong direct evidence can only
    become ADMISSIBLE_FOR_DEBT_REVIEW; debt resolution requires a later explicit
    source/operator review and authority transition.
    """
    original = deepcopy(candidate)
    debt_id = candidate.get('debt_id')
    source_class = candidate.get('source_class')
    provenance = candidate.get('provenance') if isinstance(candidate.get('provenance'), dict) else {}
    issues: list[str] = []

    if debt_id not in KNOWN_DEBTS:
        issues.append('UNKNOWN_DEBT_ID')
    if source_class not in SOURCE_CLASSES:
        issues.append('UNKNOWN_SOURCE_CLASS')
    locator = provenance.get('locator')
    content_hash = provenance.get('content_hash')
    if not isinstance(locator, str) or not locator.strip():
        issues.append('MISSING_PROVENANCE_LOCATOR')
    if not _valid_hash(content_hash):
        issues.append('INVALID_OR_MISSING_CONTENT_HASH')

    if issues:
        state = 'INTAKE_REJECTED'
    elif source_class in STRONG_REVIEW_CLASSES:
        if debt_id == 'REAL_IMMUTABLE_SEQUENCE_DATASET' and source_class != 'REAL_IMMUTABLE_DATASET':
            state = 'INTAKE_ACCEPTED_REVIEW_REQUIRED'
            issues.append('DATASET_CLASS_MISMATCH_REVIEW')
        else:
            state = 'INTAKE_ACCEPTED_REVIEW_REQUIRED'
    elif source_class in {'DERIVATIVE_FACSIMILE', 'TRANSCRIPTION'}:
        state = 'INTAKE_ACCEPTED_SUPPORTING_EVIDENCE_ONLY'
    else:
        state = 'INTAKE_INDEXED_NOT_EXECUTABLE'

    result = {
        'state': state,
        'issues': sorted(set(issues)),
        'debt_id': debt_id,
        'debt_state_before': KNOWN_DEBTS.get(debt_id),
        'debt_state_after': KNOWN_DEBTS.get(debt_id),
        'candidate_fingerprint': fingerprint(original),
        'auto_promoted': False,
        'operator_enabled': False,
        'release_action': 'NONE',
        'canonical_promotion': False,
        'empirical_promotion': False,
        'requires_explicit_authority': True,
    }
    assert candidate == original
    return result


def batch_intake(candidates: list[dict]) -> dict:
    rows = [intake(x) for x in candidates]
    return {
        'rows': rows,
        'accepted_for_review': sum(r['state'] == 'INTAKE_ACCEPTED_REVIEW_REQUIRED' for r in rows),
        'auto_promotions': sum(bool(r['auto_promoted']) for r in rows),
        'release_action': 'NONE',
        'canonical_promotion': False,
    }
