from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
D=yaml.safe_load((R/'CURRENT_RUN35354/REGISTRIES/DEBT_REGISTRY_V17_RUN35354.yaml').read_text()); C=yaml.safe_load((R/'CURRENT_RUN35354/REGISTRIES/CAPABILITY_MATRIX_V17_RUN35354.yaml').read_text()); G=yaml.safe_load((R/'CURRENT_RUN35354/REGISTRIES/LR_S_S2_SOURCE_QA.yaml').read_text())
def test_01_six_debts_preserved(): assert len(D['debts'])==6 and D['unresolved_debt_count']==6
def test_02_zero_resolved(): assert D['resolved_debt_count']==0
def test_03_trach_nhat_not_executable(): assert C['capabilities']['trach_nhat_60_day_hour_source']['full_table_executable'] is False
def test_04_calendar_not_usable(): assert C['capabilities']['historical_vietnam_calendar']['usable'] is False
def test_05_jielan_not_promoted(): assert C['capabilities']['ziwei_jielan_1581']['technical_operator_promotion'] is False
def test_06_sequence_state_preserved(): assert C['capabilities']['sequence_intelligence']['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_07_ocr_boundary_locked(): assert C['hard_boundaries']['ocr_implies_facsimile_verified'] is False
def test_08_no_majority_glyph_resolution(): assert C['hard_boundaries']['transcription_majority_resolves_glyph'] is False
def test_09_active_line_v024(): assert C['active_line']=='V0.24.x-DEV'
def test_10_next_s3(): assert G['next_after_verified']=='LR_S_S3_RUN35355'
