from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def c(): return yaml.safe_load((ROOT/'CURRENT_RUN21554/REGISTRIES/D1_CLOSURE.yaml').read_text(encoding='utf-8'))
def test_d1_cycle(): assert c()['cycle']=='LR-D/D1'
def test_129_no_universal_claim(): assert c()['inventory']['rule_bodies']==129 and c()['inventory']['universal_operator_claim'] is False
def test_d2_is_adjudication(): assert any('adjudication' in x for x in c()['remaining_for_D2'])
def test_next_pointer(): assert c()['next_run']==21555
def test_empirical_unchanged(): assert c()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
