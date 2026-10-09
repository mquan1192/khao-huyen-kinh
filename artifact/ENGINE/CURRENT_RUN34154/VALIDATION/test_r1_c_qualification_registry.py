from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
L=load('r1lab_c',R/'CURRENT_RUN34154/SEQUENCE/benchmark_lab_r1.py')
CAP=yaml.safe_load((R/'CURRENT_RUN34154/REGISTRIES/CAPABILITY_MATRIX_V13_RUN34154.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN34154/REGISTRIES/DEBT_REGISTRY_V13_RUN34154.yaml').read_text())
REG=yaml.safe_load((R/'CURRENT_RUN34154/REGISTRIES/LR_R_R1_BENCHMARK_LAB.yaml').read_text())
def ds(real=False): return L.freeze_dataset({'dataset_id':'D','provenance':'FIXTURE','rows':[[i] for i in range(80)],'real_dataset':real,'immutable':True})
def good(prospective=20): return {'outer_folds':10,'relative_skill':0.1,'corrected_significant':True,'stability':0.8,'prospective_scored':prospective}
def test_01_synthetic_never_empirical():
 o=L.qualify(ds(False),good()); assert o['state']=='NO_RELIABLE_PREDICTIVE_SIGNAL' and o['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_02_real_contract_can_reach_prospective_candidate(): assert L.qualify(ds(True),good())['state']=='PROSPECTIVE_SIGNAL_CANDIDATE'
def test_03_real_contract_requires_prospective_count(): assert L.qualify(ds(True),good(2))['state']=='OUT_OF_SAMPLE_SIGNAL_CANDIDATE'
def test_04_probability_claim_false(): assert L.qualify(ds(False),good())['probability_claim'] is False
def test_05_capability_registry_empirical_honesty(): assert CAP['capabilities']['sequence_benchmark_lab']['real_dataset_present'] is False and CAP['capabilities']['sequence_intelligence']['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_06_real_dataset_debt_preserved(): assert 'REAL_IMMUTABLE_SEQUENCE_DATASET' in {x['id'] for x in DEBT['debts']}
def test_07_active_line_dev(): assert REG['active_line']=='V0.23.x-DEV'
def test_08_consultation_boundary_preserved(): assert CAP['capabilities']['unified_consultation']['majority_vote'] is False and CAP['capabilities']['unified_consultation']['auto_execute'] is False
def test_09_next_pointer_r2(): assert REG['next_after_verified']=='LR_R_R2_RUN34155'
def test_10_hard_boundaries(): assert REG['hard_boundaries']['synthetic_rehearsal_implies_empirical_validation'] is False and REG['hard_boundaries']['budget_null_tail_fraction_is_statistical_p_value'] is False and REG['hard_boundaries']['future_leakage_allowed'] is False
