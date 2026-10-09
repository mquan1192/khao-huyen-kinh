"""V2 access/provenance classifier. Never upgrades derivative/catalog evidence to direct bytes."""
from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
LEDGER=yaml.safe_load((ROOT/'CURRENT_RUN38054/SOURCE_EVIDENCE/V2_ACCESS_PROVENANCE_LEDGER.yaml').read_text(encoding='utf-8'))
DIRECT='DIRECT_REPOSITORY_BYTES'
NON_DIRECT={'BIBLIOGRAPHIC_HOLDING_RECORD','DERIVATIVE_PUBLISHED_FACSIMILE','COMMUNITY_ACCESS_REPORT','RETROSPECTIVE_CALENDRICAL_WITNESS','MULTI_PERIOD_WITNESS','HISTORICAL_WITNESS_BOUNDARY','DIRECT_PAGE_IMAGE_OTHER_PERIOD'}
def classify(evidence_class, bytes_present=False):
    direct=(evidence_class==DIRECT and bool(bytes_present))
    return {'direct_primary_bytes':direct,'debt_closure_eligible':direct,'class':evidence_class,'fail_closed':not direct}
def calendar_targets():
    c=LEDGER['calendar_access_map']
    return {'distinct_targets':['target_1850_boundary','A1237','R2200'],'conflate':False,'all_target_bytes_recovered':all(c[k].get('source_bytes_recovered_v2',False) for k in ['target_1850_boundary','A1237','R2200'])}
def jielan_gate():
    j=LEDGER['jielan_access_map']
    return {'direct_1581_repository_bytes':bool(j['catalog_identity']['direct_repository_bytes_recovered_v2']),'derivative_is_direct':False,'community_report_authoritative':False,'imprint_variant_state':j['imprint_variants']['state'],'canonicalize_imprint':False,'operator_promotion':False}
def closure_summary():
    return {'calendar_gate':False,'jielan_gate':False,'resolved_debt_count':0,'unresolved_debt_count':6,'empirical_promotion':False}
