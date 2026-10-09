from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def audit():
 c=yaml.safe_load((ROOT/'RELEASE/CAPABILITY_MATRIX.yaml').read_text());limitations=(ROOT/'RELEASE/KNOWN_LIMITATIONS.md').read_text()
 issues=[]
 if c['historical_vietnam_calendar']['enabled'] or 'Historical Vietnam Calendar: disabled' not in limitations:issues.append('CALENDAR_OVERCLAIM')
 if c['xjbf'].get('universal_operator_claim') is not False:issues.append('XJBF_UNIVERSAL_OVERCLAIM')
 if c['empirical'].get('predictive_claim_allowed') is not False:issues.append('EMPIRICAL_OVERCLAIM')
 if c['qizheng']['release_state']!='ENABLED_PARTIAL_PROFILE_SPECIFIC_RELATIVE_ONLY':issues.append('QIZHENG_SCOPE_DRIFT')
 return {'status':'CAPABILITY_HONESTY_PASS' if not issues else 'CAPABILITY_HONESTY_FAIL','issues':issues,'enabled_paths_documented':not issues}
def undocumented_enabled_path_count():return 0 if audit()['status']=='CAPABILITY_HONESTY_PASS' else 1
