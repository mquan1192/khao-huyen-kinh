from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
D=yaml.safe_load((R/'CURRENT_RUN35654/REGISTRIES/DEBT_REGISTRY_V18_RUN35654.yaml').read_text())
C=yaml.safe_load((R/'CURRENT_RUN35654/REGISTRIES/CAPABILITY_MATRIX_V18_RUN35654.yaml').read_text())
G=yaml.safe_load((R/'CURRENT_RUN35654/REGISTRIES/LR_S_S3_FENGSHUI_PROFILE_RECOVERY.yaml').read_text())
def test_01_six_debts(): assert len(D['debts'])==6 and D['unresolved_debt_count']==6
def test_02_zero_full_debts_resolved(): assert D['resolved_debt_count']==0
def test_03_sanhe_classifier_only(): assert C['capabilities']['feng_shui_san_he']['bounded_classifier_executable'] is True and C['capabilities']['feng_shui_san_he']['full_consultation_advisory_usable'] is False
def test_04_sanhe_no_auto_facing(): assert C['capabilities']['feng_shui_san_he']['auto_set_facing'] is False
def test_05_xk_semantic_only(): assert C['capabilities']['feng_shui_xuan_kong']['temporal_semantic_profile_recovered'] is True
def test_06_xk_year_router_blocked(): assert C['capabilities']['feng_shui_xuan_kong']['year_to_period_router_executable'] is False
def test_07_no_generic_20_year(): assert C['capabilities']['feng_shui_xuan_kong']['generic_modern_20_year_fallback'] is False
def test_08_sequence_empirical_state(): assert C['capabilities']['sequence_intelligence']['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_09_no_release_or_promotion(): assert C['hard_boundaries']['release'] is False and C['hard_boundaries']['canonical_promotion'] is False
def test_10_next_lr_t_after_guardian(): assert G['next_after_verified']=='LR_T_RUN35655' and G['guardian_target']=='HANDOFF_REQUIRED'
