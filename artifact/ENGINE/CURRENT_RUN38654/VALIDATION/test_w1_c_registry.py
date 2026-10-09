from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_phase(): assert y('CURRENT_RUN38654/REGISTRIES/LR_W_W1_DEBT_CLOSURE_ADMISSIBILITY.yaml')['phase']=='W1_DEBT_CLOSURE_ADMISSIBILITY'
def test_02_zero_resolved(): assert y('CURRENT_RUN38654/REGISTRIES/DEBT_REGISTRY_V25_RUN38654.yaml')['resolved_debt_count']==0
def test_03_six_unresolved(): assert y('CURRENT_RUN38654/REGISTRIES/DEBT_REGISTRY_V25_RUN38654.yaml')['unresolved_debt_count']==6
def test_04_gate_active(): assert y('CURRENT_RUN38654/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38654.yaml')['capabilities']['debt_closure_admissibility_gate']['usable']
def test_05_trach_subset_active(): assert y('CURRENT_RUN38654/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38654.yaml')['capabilities']['trach_nhat_bounded_subset']['usable']
def test_06_trach_full_blocked(): assert not y('CURRENT_RUN38654/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38654.yaml')['capabilities']['trach_nhat_full_table']['usable']
def test_07_sanhe_full_blocked(): assert not y('CURRENT_RUN38654/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38654.yaml')['capabilities']['san_he_full_site_advisory']['usable']
def test_08_xk_full_blocked(): assert not y('CURRENT_RUN38654/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38654.yaml')['capabilities']['xuan_kong_full_grid']['usable']
def test_09_empirical_blocked(): assert not y('CURRENT_RUN38654/REGISTRIES/CAPABILITY_MATRIX_V25_RUN38654.yaml')['capabilities']['sequence_empirical']['usable']
def test_10_guardian_target(): assert y('CURRENT_RUN38654/REGISTRIES/LR_W_W1_DEBT_CLOSURE_ADMISSIBILITY.yaml')['guardian_target']=='HANDOFF_REQUIRED'
