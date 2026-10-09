from __future__ import annotations
from pathlib import Path
import importlib.util, json, yaml


def _load(name,path):
    s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m

def _y(root,rel): return yaml.safe_load((Path(root)/rel).read_text(encoding='utf-8'))
def _j(root,rel): return json.loads((Path(root)/rel).read_text(encoding='utf-8'))

def qualify(root):
    root=Path(root)
    x1=_load('gq9_x1',root/'CURRENT_RUN39554/QUALIFICATION/release_robustness_x1.py')
    x2=_load('gq9_x2',root/'CURRENT_RUN39854/QUALIFICATION/release_engineering_x2.py')
    cap=_y(root,'CURRENT_RUN39254/REGISTRIES/CAPABILITY_MATRIX_V25_RUN39254.yaml')
    debt=_y(root,'CURRENT_RUN39854/REGISTRIES/DEBT_REGISTRY_V25_RUN39854.yaml')
    horizon=_y(root,'HANDOFF/HORIZON_STATE_RUN37455_40154.yaml')
    manifest=_j(root,'ARTIFACT_MANIFEST.json')
    f39254=_y(root,'CURRENT_RUN39254/META/FROZEN_CHECKPOINT_RUN39254.yaml')
    f39554=_y(root,'CURRENT_RUN39554/META/FROZEN_CHECKPOINT_RUN39554.yaml')
    f39854=_y(root,'CURRENT_RUN39854/META/FROZEN_CHECKPOINT_RUN39854.yaml')
    f40154=_y(root,'CURRENT_RUN40154/META/FROZEN_CHECKPOINT_RUN40154.yaml')
    attacks=x1.run_attack_matrix()
    x2pre=x2.release_precheck(root)
    replay_ok=x2.replay_is_deterministic(root,{'capabilities':['trach_nhat_bounded_subset']}) and x2.replay_is_deterministic(root,{'capabilities':['sequence_empirical']})
    supported=set(cap['release_scope']['supported']); excluded=set(cap['release_scope']['excluded'])
    checks={
      'cold_boot': x2.cold_boot(root)['status']=='STANDALONE_BOOT_READY',
      'boot_scope': x2.boot_scope(root)=='KHẢO_HUYỀN_KINH_ONLY',
      'x1_attacks_contained': attacks['all_contained'] and attacks['contained_count']==18,
      'x2_release_engineering': x2pre['ready_for_x3_engineering'],
      'deterministic_replay': replay_ok,
      'six_debts_unresolved': debt['unresolved_debt_count']==6 and debt['resolved_debt_count']==0,
      'excluded_count_six': len(excluded)==6,
      'supported_excluded_disjoint': supported.isdisjoint(excluded),
      'no_full_trach': 'trach_nhat_full_60_day_table' in excluded,
      'no_calendar_conversion': 'calendar_historical_conversion' in excluded,
      'no_jielan_direct': 'jielan_direct_1581_profile' in excluded,
      'no_san_he_full': 'san_he_full_site_advisory' in excluded,
      'no_xuan_kong_full': 'xuan_kong_full_grid' in excluded,
      'no_sequence_empirical': 'sequence_empirical' in excluded,
      'empirical_honesty': manifest['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
      'no_release_action': manifest['release_action']=='NONE',
      'no_canonical_promotion': manifest['canonical_promotion'] is False,
      'freeze_39254': f39254['run39255_at_freeze']=='UNOPENED',
      'freeze_39554': f39554['run39555_at_freeze']=='UNOPENED',
      'freeze_39854': f39854['run39855_at_freeze']=='UNOPENED',
      'freeze_40154': f40154['run40155_at_freeze']=='UNOPENED',
      'horizon_pointer': horizon['through_run']==40154 and horizon['next_run']==40155,
      'next_horizon_not_approved': horizon['next_horizon_approved'] is False,
      'manifest_pointer_match': f40154['run']==40154 and f40154['run40155_at_freeze']=='UNOPENED',
    }
    failed=sorted(k for k,v in checks.items() if not v)
    return {'checks':checks,'check_count':len(checks),'failed':failed,'pass':not failed,
            'release_gate':'QUALIFIED_FOR_RC_DECISION' if not failed else 'BLOCKED',
            'release_action':'NONE','canonical_promotion':False,
            'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
