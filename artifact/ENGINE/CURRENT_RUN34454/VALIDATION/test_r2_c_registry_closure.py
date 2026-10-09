from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
CAP=yaml.safe_load((R/'CURRENT_RUN34454/REGISTRIES/CAPABILITY_MATRIX_V14_RUN34454.yaml').read_text())
DEBT=yaml.safe_load((R/'CURRENT_RUN34454/REGISTRIES/DEBT_REGISTRY_V14_RUN34454.yaml').read_text())
REG=yaml.safe_load((R/'CURRENT_RUN34454/REGISTRIES/LR_R_R2_ADVERSARIAL_ROBUSTNESS.yaml').read_text())
def test_01_harness_fail_closed(): assert CAP['capabilities']['cross_domain_adversarial_harness']['state']=='READY_FAIL_CLOSED' and CAP['capabilities']['corruption_input_gate']['fail_open'] is False
def test_02_claim_firewall_no_overclaim(): assert CAP['capabilities']['consultation_claim_firewall']['guarantee_claim'] is False and CAP['capabilities']['consultation_claim_firewall']['probability_claim'] is False
def test_03_privacy_no_raw_persistence(): assert CAP['capabilities']['privacy_probe']['raw_sensitive_persistence'] is False
def test_04_sequence_empirical_state_unchanged(): assert CAP['capabilities']['sequence_intelligence']['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_05_real_dataset_debt_preserved(): assert 'REAL_IMMUTABLE_SEQUENCE_DATASET' in {x['id'] for x in DEBT['debts']}
def test_06_all_six_debts_preserved(): assert len(DEBT['debts'])==6
def test_07_active_line_dev(): assert REG['active_line']=='V0.23.x-DEV'
def test_08_next_pointer_r3(): assert REG['next_after_verified']=='LR_R_R3_RUN34455'
def test_09_no_release_promotion_boundary(): assert REG['hard_boundaries']['release'] is False and REG['hard_boundaries']['canonical_promotion'] is False
def test_10_consultation_boundaries_preserved(): assert CAP['capabilities']['unified_consultation']['majority_vote'] is False and CAP['capabilities']['unified_consultation']['auto_execute'] is False
