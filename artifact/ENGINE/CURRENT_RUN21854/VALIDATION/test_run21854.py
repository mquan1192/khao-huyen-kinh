from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
def c():return yaml.safe_load((R/'CURRENT_RUN21854/REGISTRIES/D2_CLOSURE.yaml').read_text())
def test_cycle():assert c()['cycle']=='LR-D/D2'
def test_has_ranker():assert any('ranker' in x for x in c()['capabilities'])
def test_no_universal_weights():assert any('scalar' in x for x in c()['hard_limits'])
def test_next_d3():assert c()['next_run']==21855 and c()['next_phase']=='LR-D/D3'
def test_empirical_unchanged():assert c()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
