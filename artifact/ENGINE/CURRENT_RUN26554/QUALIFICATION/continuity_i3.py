from pathlib import Path
import yaml,json
ROOT=Path(__file__).resolve().parents[2]
def audit():
 h=yaml.safe_load((ROOT/'HANDOFF/HORIZON_STATE_RUN21255_26654.yaml').read_text());p=(ROOT/'DEVELOPMENT/ACTIVE_VERSION_POLICY_OVERRIDE_2026-09-13.md').read_text();m=json.loads((ROOT/'ARTIFACT_MANIFEST.json').read_text())
 return {'state':'PASS' if h['active_line'].startswith('V0.') and h['primary_environment']=='GPT_CHAT' and h['work_policy']=='FALLBACK_ONLY' and not h['canonical_promotion'] else 'FAIL','active_line':h['active_line'],'primary_environment':h['primary_environment'],'work_policy':h['work_policy'],'historical_v1_archive':'ARCHIVE' in p.upper(),'canonical_promotion':h['canonical_promotion'],'manifest_next':m['next_run']}
