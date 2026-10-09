from pathlib import Path
import yaml
BASE=Path(__file__).resolve().parents[2]
D=yaml.safe_load((BASE/'CURRENT_RUN27854/REGISTRIES/K1_CLOSURE_RUN27854.yaml').read_text())
def test_cycle(): assert D['cycle']=='LR-K/K1'
def test_line(): assert D['active_line']=='V0.17.x-DEV'
def test_jielan_blocked(): assert D['blockers']['JIELAN_1581_DIRECT_PRIMARY']=='BLOCKED_PRIMARY_PASSAGE'
def test_next(): assert D['next_run']==27855
def test_not_full_universal(): assert 'FULL' not in set(D['capabilities'].values())
