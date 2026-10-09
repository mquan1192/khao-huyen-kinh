from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
REG=yaml.safe_load((R/'CURRENT_RUN35954/REGISTRIES/LR_T_T1_OPERATOR_MATERIALIZATION.yaml').read_text())
CAP=yaml.safe_load((R/'CURRENT_RUN35954/REGISTRIES/CAPABILITY_MATRIX_V19_RUN35954.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN35954/REGISTRIES/DEBT_REGISTRY_V19_RUN35954.yaml').read_text())
BASE=yaml.safe_load((R/'CURRENT_RUN35954/META/FROZEN_BASE_RUN35654.yaml').read_text())
def test_01_base_safe(): assert BASE['state']=='HANDOFF_VERIFIED_SAFE'
def test_02_six_debts_preserved(): assert DEBT['unresolved_debt_count']==6 and DEBT['resolved_debt_count']==0
def test_03_sanhe_bounded_usable(): assert CAP['capabilities']['san_he_bounded_classifier']['usable'] is True
def test_04_sanhe_full_blocked(): assert CAP['capabilities']['san_he_full_advisory']['usable'] is False
def test_05_xk_router_blocked(): assert CAP['capabilities']['xuan_kong_year_router']['usable'] is False
def test_06_hour_full_table_blocked(): assert CAP['capabilities']['trach_nhat_full_60_day_hour_table']['usable'] is False
def test_07_historical_calendar_blocked(): assert CAP['capabilities']['historical_vietnam_calendar']['usable'] is False
def test_08_empirical_sequence_blocked(): assert CAP['capabilities']['sequence_intelligence_empirical']['usable'] is False
def test_09_no_release_promotion(): assert REG['hard_boundaries']['release'] is False and REG['hard_boundaries']['canonical_promotion'] is False
def test_10_next_t2_after_guardian(): assert REG['guardian_target']=='HANDOFF_REQUIRED' and REG['next_after_verified']=='LR_T_T2_RUN35955'
