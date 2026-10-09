from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
def d():return yaml.safe_load((R/'CURRENT_RUN21604/REGISTRIES/D2_ADJUDICATION_MATRIX.yaml').read_text())
def test_six_levels():assert len(d()['six_levels'])==6
def test_upper():assert d()['six_levels'][0]['description']=='吉足勝凶'
def test_lowest_allji():assert d()['six_levels'][-1]['with_de']=='ALL_AFFAIRS_JI'
def test_no_weight_retrojection():assert 'NO_NUMERIC_WEIGHT' in d()['hard_rule']
def test_nonempirical():assert d()['empirical_claim'] is False
