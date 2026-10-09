"""Fail-closed evidence promotion rules for LR-S/S1."""
ANOMALIES = {
    "HEADING_JIHAI_SUSPECT": {"observed": "巳亥日十二時", "resolved": False},
    "HEADING_RENZI_MISSING": {"observed": None, "resolved": False},
}


def trach_nhat_status(*, transcription_present=True, facsimile_qa=False, anomaly_resolution=None):
    anomaly_resolution = anomaly_resolution or {}
    unresolved = [k for k, v in ANOMALIES.items() if not anomaly_resolution.get(k, v["resolved"])]
    executable = bool(transcription_present and facsimile_qa and not unresolved)
    return {
        "state": "FULL_TABLE_SOURCE_VERIFIED" if executable else "SOURCE_REVIEW_REQUIRED",
        "transcription_present": bool(transcription_present),
        "facsimile_qa": bool(facsimile_qa),
        "unresolved_anomalies": unresolved,
        "full_table_executable": executable,
        "interpolation_allowed": False,
    }


def calendar_status(*, target_boundary_bytes=False, late_nguyen_witnesses=(1933, 1942, 1944)):
    return {
        "state": "TARGET_TABLE_READY" if target_boundary_bytes else "TARGET_BOUNDARY_BLOCKED",
        "late_nguyen_witnesses": list(late_nguyen_witnesses),
        "cross_period_substitution": False,
        "modern_astronomy_fallback": False,
        "usable": bool(target_boundary_bytes),
    }


def jielan_status(*, direct_1581_page_bytes=False):
    return {
        "state": "DIRECT_PRIMARY_PAGE_BYTES_READY" if direct_1581_page_bytes else "SOURCE_LOCATED_ACCESS_RESTRICTED",
        "technical_operator_promotion": bool(direct_1581_page_bytes),
    }


def s1_summary():
    return {
        "state": "MATERIAL_REGRADING_WITHOUT_OPERATOR_PROMOTION",
        "debt_count": 6,
        "release": False,
        "canonical_promotion": False,
        "empirical_validation": False,
    }
