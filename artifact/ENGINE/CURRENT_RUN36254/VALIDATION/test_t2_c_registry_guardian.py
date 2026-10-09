from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
REG=yaml.safe_load((R/'CURRENT_RUN36254/REGISTRIES/LR_T_T2_CONSULTATION_BRIDGE.yaml').read_text())
CAP=yaml.safe_load((R/'CURRENT_RUN36254/REGISTRIES/CAPABILITY_MATRIX_V20_RUN36254.yaml').read_text())
D=yaml.safe_load((R/'CURRENT_RUN36254/REGISTRIES/DEBT_REGISTRY_V20_RUN36254.yaml').read_text())
BASE=yaml.safe_load((R/'CURRENT_RUN36254/META/FROZEN_BASE_RUN35954.yaml').read_text())
def test_01_base_safe(): assert BASE['state']=='HANDOFF_VERIFIED_SAFE'
def test_02_six_debts(): assert D['unresolved_debt_count']==6 and D['resolved_debt_count']==0
def test_03_bridge_usable(): assert CAP['capabilities']['t2_consultation_bridge']['usable'] is True
def test_04_advisory_upgrade_blocked(): assert CAP['capabilities']['advisory_upgrade']['usable'] is False
def test_05_partial_execution_blocked(): assert CAP['capabilities']['partial_execution_on_mixed_batch']['usable'] is False
def test_06_physical_action_blocked(): assert CAP['capabilities']['physical_auto_action']['usable'] is False
def test_07_xk_router_still_blocked(): assert CAP['capabilities']['xuan_kong_year_router']['usable'] is False
def test_08_full_hour_still_blocked(): assert CAP['capabilities']['trach_nhat_full_60_day_hour_table']['usable'] is False
def test_09_no_release_empirical(): assert REG['hard_boundaries']['release'] is False and REG['hard_boundaries']['empirical_validation'] is False
def test_10_next_t3_after_guardian(): assert REG['guardian_target']=='HANDOFF_REQUIRED' and REG['next_after_verified']=='LR_T_T3_RUN36255'
