from pathlib import Path
import yaml, json
R=Path(__file__).resolve().parents[2]
DEBT=yaml.safe_load((R/'CURRENT_RUN35054/REGISTRIES/DEBT_REGISTRY_V16_RUN35054.yaml').read_text())
CAP=yaml.safe_load((R/'CURRENT_RUN35054/REGISTRIES/CAPABILITY_MATRIX_V16_RUN35054.yaml').read_text())
REG=yaml.safe_load((R/'CURRENT_RUN35054/REGISTRIES/LR_S_S1_EVIDENCE_RECOVERY.yaml').read_text())
H=yaml.safe_load((R/'HANDOFF/HORIZON_STATE_RUN34755_37454.yaml').read_text())
F=yaml.safe_load((R/'CURRENT_RUN35054/META/FROZEN_CHECKPOINT_RUN35054.yaml').read_text())
def test_01_user_approval_opens_new_horizon(): assert H['approved'] is True and H['approval_basis']=='USER_EXPLICIT_CONTINUE_2026_09_18'
def test_02_run34755_opened_legally(): assert H['run34755_opened'] is True
def test_03_run35055_unopened_at_checkpoint(): assert F['run35055_at_freeze']=='UNOPENED'
def test_04_exactly_six_debts_remain(): assert DEBT['unresolved_debt_count']==6 and DEBT['resolved_debt_count']==0 and len(DEBT['debts'])==6
def test_05_60day_debt_regraded_not_resolved(): assert 'FACSIMILE_QA_PENDING' in next(x['state'] for x in DEBT['debts'] if x['id']=='TRACH_NHAT_FULL_60_DAY_HOUR_TABLE')
def test_06_sequence_empirical_debt_preserved(): assert next(x['state'] for x in DEBT['debts'] if x['id']=='REAL_IMMUTABLE_SEQUENCE_DATASET')=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_07_active_line_dev(): assert CAP['active_line']=='V0.24.x-DEV'
def test_08_no_release_or_promotion(): assert REG['hard_boundaries']['release'] is False and REG['hard_boundaries']['canonical_promotion'] is False
def test_09_s1_operator_promotion_forbidden(): assert REG['hard_boundaries']['operator_promotion_in_s1'] is False
def test_10_next_pointer_s2_after_verified(): assert REG['next_after_verified']=='LR_S_S2_RUN35055'
