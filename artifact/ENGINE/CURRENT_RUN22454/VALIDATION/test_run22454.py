from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
def c():return yaml.safe_load((R/'CURRENT_RUN22454/REGISTRIES/E1_CLOSURE.yaml').read_text())
def test_cycle(): assert c()['cycle']=='LR-E/E1'
def test_next(): assert c()['next_run']==22455
def test_zero_x(): assert c()['active_line'].startswith('V0.11')
def test_jielan_blocked(): assert any('Jielan' in x for x in c()['limitations'])
def test_no_promote(): assert c()['canonical_promotion'] is False
