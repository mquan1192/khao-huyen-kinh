DIRECT_CLASSES={"DIRECT_REPOSITORY_BYTES","DIRECT_FACSIMILE_OBJECT"}
DERIVATIVE_CLASSES={"DERIVATIVE_PUBLISHED_FACSIMILE","OCR_TRANSCRIPTION","BIBLIOGRAPHIC_HOLDING_RECORD","COMMUNITY_ACCESS_REPORT"}

def classify_witness(kind, bytes_available=False, exact_page_verified=False, independent_witness=False):
    direct=kind in DIRECT_CLASSES and bytes_available
    page_ok=direct and exact_page_verified
    closure=page_ok and independent_witness
    return {
        "kind":kind,
        "direct_primary_bytes":direct,
        "exact_page_verified":bool(exact_page_verified),
        "independent_witness":bool(independent_witness),
        "debt_closure_eligible":closure,
        "fail_closed":not closure,
    }

def trach_nhat_gate():
    return {
        "direct_scan_objects": ["CADAL06067698","CADAL06056523"],
        "additional_public_scan_route":"SSID-12152601_VOL27_32_PDF",
        "scan_object_count":3,
        "exact_anomaly_glyphs_verified":False,
        "sequence_imputation_allowed":False,
        "operator_promotion":False,
        "state":"MULTIPLE_DIRECT_SCAN_ROUTES_EXACT_ANOMALY_PAGE_QA_INCOMPLETE",
    }

def calendar_gate():
    return {
        "targets":["1850_BOUNDARY","A1237","R2200"],
        "conflate_targets":False,
        "table_bytes_recovered":False,
        "historical_conversion_enabled":False,
    }

def jielan_gate():
    return {
        "work":"新刻纂集紫微斗數捷覽",
        "1581_imprint_claim_supported_by_published_facsimile_description":True,
        "direct_repository_bytes":False,
        "derivative_facsimile_is_direct_repository":False,
        "imprint_variants_resolved":False,
        "operator_promotion":False,
    }

def primary_witness_matrix():
    return {
        "TRACH_NHAT_FULL_60_DAY_HOUR_TABLE":"PRIMARY_SCAN_OBJECTS_CONFIRMED_PAGE_QA_PENDING",
        "CALENDAR_TABLE_BYTES":"BLOCKED_TABLE_BYTES",
        "JIELAN_1581_DIRECT_PRIMARY":"BLOCKED_DIRECT_REPOSITORY_BYTES",
        "SAN_HE_EXECUTABLE_PROFILE":"BOUNDED_CLASSIFIER_ONLY_PROFILE_CONFLICT",
        "XUAN_KONG_EPOCH_FLYING_STAR":"SEMANTIC_ONLY_EPOCH_OPERATOR_BLOCKED",
        "REAL_IMMUTABLE_SEQUENCE_DATASET":"NO_RELIABLE_BASIS_NO_REAL_DATASET",
    }

def closure_summary():
    m=primary_witness_matrix()
    return {"resolved_debt_count":0,"unresolved_debt_count":len(m),"lr_w_eligible_full_closures":0}
