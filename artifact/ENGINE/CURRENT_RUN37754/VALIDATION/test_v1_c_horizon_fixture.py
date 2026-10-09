from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
H=yaml.safe_load((R/'HANDOFF/HORIZON_STATE_RUN37455_40154.yaml').read_text());F=yaml.safe_load((R/'CURRENT_RUN37754/META/FIXTURE_REPAIR_LOG_RUN37754.yaml').read_text());D=yaml.safe_load((R/'CURRENT_RUN37754/REGISTRIES/DEBT_REGISTRY_V25_RUN37754.yaml').read_text());C=yaml.safe_load((R/'CURRENT_RUN37754/REGISTRIES/CAPABILITY_MATRIX_V25_RUN37754.yaml').read_text());G=yaml.safe_load((R/'CURRENT_RUN37754/REGISTRIES/LR_V_V1_PRIMARY_WITNESS_RECOVERY.yaml').read_text());B=yaml.safe_load((R/'CURRENT_RUN37754/META/FROZEN_BASE_RUN37454.yaml').read_text());Z=yaml.safe_load((R/'CURRENT_RUN37754/META/FROZEN_CHECKPOINT_RUN37754.yaml').read_text())
def test_01_user_approved_horizon(): assert H['approved'] is True and 'USER_EXPLICIT_MEGA_LONG' in H['approval_basis']
def test_02_line_v025(): assert C['active_line']=='V0.25.x-DEV'
def test_03_base_safe(): assert B['state']=='HANDOFF_VERIFIED_SAFE'
def test_04_gq8_base(): assert B['grand_qualification_viii']=='PASS'
def test_05_fixture_class(): assert F['classification']=='FIXTURE_VERSION_EXPECTATION_DRIFT'
def test_06_two_repairs(): assert len(F['repairs'])==2 and all(x['domain_logic_changed'] is False for x in F['repairs'])
def test_07_six_debts(): assert D['unresolved_debt_count']==6 and D['resolved_debt_count']==0
def test_08_no_release(): assert G['hard_boundaries']['release'] is False and G['hard_boundaries']['canonical_promotion'] is False
def test_09_run37755_unopened(): assert Z['run37755_at_freeze']=='UNOPENED'
def test_10_next_v2(): assert G['next_after_verified']=='LR_V_V2_RUN37755'
