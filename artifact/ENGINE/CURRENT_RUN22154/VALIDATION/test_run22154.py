from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
def c():return yaml.safe_load((R/'CURRENT_RUN22154/REGISTRIES/LR_D_CLOSURE.yaml').read_text())
def test_cycle():assert c()['cycle']=='LR-D'
def test_future_search():assert any('future modern' in x for x in c()['capabilities'])
def test_hour_limitation():assert any('60-day' in x for x in c()['limitations'])
def test_next_lr_e():assert c()['next_run']==22155 and c()['next_phase']=='LR-E'
def test_stays_0x():assert c()['version_checkpoint'].startswith('V0.10')
