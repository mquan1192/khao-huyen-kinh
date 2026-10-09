from pathlib import Path
import yaml
B=Path(__file__).resolve().parents[2];D=yaml.safe_load((B/'CURRENT_RUN28454/REGISTRIES/LR_K_CLOSURE_RUN28454.yaml').read_text())
def test_lr(): assert D['long_run']=='LR-K'
def test_three(): assert D['K1'].startswith('CLOSED') and D['K2'].startswith('CLOSED') and D['K3'].startswith('CLOSED')
def test_no_vote(): assert 'NO_MAJORITY_VOTE' in D['hard_rules']
def test_editorial_boundary(): assert 'LATER_EDITORIAL' in D['capabilities']['liuyao_najia']
def test_next(): assert D['next_run']==28455 and D['next_long_run']=='LR-L'
