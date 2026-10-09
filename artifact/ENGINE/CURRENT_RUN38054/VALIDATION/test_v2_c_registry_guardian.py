from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_registry_phase(): assert y('CURRENT_RUN38054/REGISTRIES/LR_V_V2_PRIMARY_ACCESS_PROVENANCE.yaml')['phase']=='V2_PRIMARY_ACCESS_PROVENANCE'
def test_02_active_line(): assert y('CURRENT_RUN38054/REGISTRIES/LR_V_V2_PRIMARY_ACCESS_PROVENANCE.yaml')['active_line']=='V0.25.x-DEV'
def test_03_guardian_target(): assert y('CURRENT_RUN38054/REGISTRIES/LR_V_V2_PRIMARY_ACCESS_PROVENANCE.yaml')['guardian_target']=='HANDOFF_REQUIRED'
def test_04_calendar_substitution_false(): assert y('CURRENT_RUN38054/REGISTRIES/LR_V_V2_PRIMARY_ACCESS_PROVENANCE.yaml')['hard_boundaries']['cross_period_calendar_substitution'] is False
def test_05_jielan_derivative_false(): assert y('CURRENT_RUN38054/REGISTRIES/LR_V_V2_PRIMARY_ACCESS_PROVENANCE.yaml')['hard_boundaries']['derivative_jielan_equals_direct_repository_primary'] is False
def test_06_debts_six(): assert y('CURRENT_RUN38054/REGISTRIES/DEBT_REGISTRY_V25_RUN38054.yaml')['unresolved_debt_count']==6
def test_07_resolved_zero(): assert y('CURRENT_RUN38054/REGISTRIES/DEBT_REGISTRY_V25_RUN38054.yaml')['resolved_debt_count']==0
def test_08_calendar_blocked(): assert y('CURRENT_RUN38054/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38054.yaml')['capabilities']['calendar_historical_conversion']['usable'] is False
def test_09_jielan_blocked(): assert y('CURRENT_RUN38054/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38054.yaml')['capabilities']['jielan_direct_1581_repository_bytes']['usable'] is False
def test_10_sequence_empirical_blocked(): assert y('CURRENT_RUN38054/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38054.yaml')['capabilities']['sequence_empirical']['usable'] is False
