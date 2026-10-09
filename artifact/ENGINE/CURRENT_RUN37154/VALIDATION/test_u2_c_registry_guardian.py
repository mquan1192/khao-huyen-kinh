from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
REG=yaml.safe_load((R/'CURRENT_RUN37154/REGISTRIES/LR_U_U2_DATASET_ONBOARDING.yaml').read_text());CAP=yaml.safe_load((R/'CURRENT_RUN37154/REGISTRIES/CAPABILITY_MATRIX_V23_RUN37154.yaml').read_text());D=yaml.safe_load((R/'CURRENT_RUN37154/REGISTRIES/DEBT_REGISTRY_V23_RUN37154.yaml').read_text());BASE=yaml.safe_load((R/'CURRENT_RUN37154/META/FROZEN_BASE_RUN36854.yaml').read_text())
def test_01_base_safe(): assert BASE['state']=='HANDOFF_VERIFIED_SAFE'
def test_02_six_debts(): assert D['unresolved_debt_count']==6 and D['resolved_debt_count']==0
def test_03_onboarding_gate_active(): assert CAP['capabilities']['dataset_onboarding_gate']['usable'] is True
def test_04_synthetic_rehearsal_nonempirical(): assert CAP['capabilities']['synthetic_rehearsal']['state']=='ACTIVE_NON_EMPIRICAL'
def test_05_empirical_forecast_blocked(): assert CAP['capabilities']['canonical_empirical_forecast']['usable'] is False
def test_06_probability_blocked(): assert CAP['capabilities']['predictive_probability_claim']['usable'] is False
def test_07_canonical_empirical_state(): assert REG['canonical_empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_08_onboarding_not_validated(): assert REG['contract']['onboarding_ready_equals_empirical_validated'] is False
def test_09_no_release_promotion(): assert REG['hard_boundaries']['release'] is False and REG['hard_boundaries']['canonical_promotion'] is False
def test_10_next_u3(): assert REG['guardian_target']=='HANDOFF_REQUIRED' and REG['next_after_verified']=='LR_U_U3_RUN37155'
