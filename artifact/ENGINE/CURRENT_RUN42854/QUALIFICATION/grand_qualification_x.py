from __future__ import annotations
from pathlib import Path
import importlib.util, json, yaml

def _load(name,path):
    s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m

def _y(root,rel): return yaml.safe_load((Path(root)/rel).read_text(encoding='utf-8'))
def _j(root,rel): return json.loads((Path(root)/rel).read_text(encoding='utf-8'))

def qualify(root):
    root=Path(root)
    gq9=_load('gqx_gq9',root/'CURRENT_RUN40154/QUALIFICATION/grand_qualification_ix.py')
    y3=_load('gqx_y3',root/'CURRENT_RUN41054/QUALIFICATION/operational_qualification_y3.py')
    z3=_load('gqx_z3',root/'CURRENT_RUN41954/PORTABILITY/portability_qualifier_z3.py')
    aa1=_load('gqx_aa1',root/'CURRENT_RUN42254/INTAKE/external_debt_intake_aa1.py')
    aa2=_load('gqx_aa2',root/'CURRENT_RUN42554/REHEARSAL/rc_package_rehearsal_aa2.py')
    manifest=_j(root,'ARTIFACT_MANIFEST.json')
    pointer=_y(root,'DEVELOPMENT/CURRENT_DEV_POINTER.yaml')
    horizon=_y(root,'HANDOFF/HORIZON_STATE_RUN40155_42854.yaml')
    debt=_y(root,'CURRENT_RUN39254/REGISTRIES/DEBT_REGISTRY_V25_RUN39254.yaml')
    f42254=_y(root,'CURRENT_RUN42254/META/FROZEN_CHECKPOINT_RUN42254.yaml')
    f42554=_y(root,'CURRENT_RUN42554/META/FROZEN_CHECKPOINT_RUN42554.yaml')
    f42854=_y(root,'CURRENT_RUN42854/META/FROZEN_CHECKPOINT_RUN42854.yaml')
    safe={'release_action':'NONE','canonical_promotion':False,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
    aa1_sample=aa1.intake({'debt_id':'CALENDAR_TABLE_BYTES','source_class':'DIRECT_REPOSITORY_BYTES','provenance':{'locator':'rehearsal:item','content_hash':'c'*64}})
    aa2_plan=aa2.package_plan(safe,'V0.26.0-RC1-REHEARSAL')
    checks={
      'gqix_history_still_passes': gq9.qualify(root)['pass'],
      'operational_y3_passes': y3.qualify()['pass'],
      'portability_z3_ready': z3.qualify(root)['state']=='PORTABILITY_READY',
      'aa1_non_promotional': aa1_sample['auto_promoted'] is False and aa1_sample['operator_enabled'] is False,
      'aa1_review_only': aa1_sample['state']=='INTAKE_ACCEPTED_REVIEW_REQUIRED',
      'aa2_dry_run_ready': aa2_plan['state']=='REHEARSAL_READY',
      'aa2_no_release_artifact': aa2_plan['release_artifact_created'] is False,
      'six_debts_unresolved': debt['unresolved_debt_count']==6 and debt['resolved_debt_count']==0,
      'manifest_release_none': manifest.get('release_action')=='NONE',
      'pointer_release_none': pointer.get('release_action')=='NONE',
      'manifest_canonical_false': manifest.get('canonical_promotion') is False,
      'pointer_canonical_false': pointer.get('canonical_promotion') is False,
      'empirical_honesty_manifest': manifest.get('empirical_state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
      'empirical_honesty_pointer': pointer.get('empirical_state')=='NO_RELIABLE_BASIS_NO_REAL_DATASET',
      'freeze_42254': f42254.get('run42255_at_freeze')=='UNOPENED',
      'freeze_42554': f42554.get('run42555_at_freeze')=='UNOPENED',
      'freeze_42854': f42854.get('run42855_at_freeze')=='UNOPENED',
      'horizon_terminal_pointer': horizon.get('through_run')==42854 and horizon.get('next_run')==42855,
      'pointer_terminal_match': pointer.get('current_run')==42854 and pointer.get('next_run')==42855,
      'run42855_unopened': pointer.get('run42855_opened') is False,
      'next_horizon_not_approved_pointer': pointer.get('next_horizon_approved') is False,
      'next_horizon_not_approved_horizon': horizon.get('next_horizon_approved') is False,
      'active_line_v026': pointer.get('active_line')=='V0.26.x-DEV',
      'release_still_explicit_authority_only': aa2_plan['requires_explicit_release_authority'] is True,
    }
    failed=sorted(k for k,v in checks.items() if not v)
    return {
      'checks':checks,'check_count':len(checks),'failed':failed,'pass':not failed,
      'release_gate':'QUALIFIED_FOR_RC_DECISION_REFRESHED' if not failed else 'BLOCKED',
      'suggested_rc_version':'V0.26.0-RC1' if not failed else None,
      'release_action':'NONE','canonical_promotion':False,
      'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET',
      'next_horizon_approved':False,
    }
