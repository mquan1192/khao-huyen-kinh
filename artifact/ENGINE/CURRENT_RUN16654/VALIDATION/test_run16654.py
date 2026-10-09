from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'TAIYI/annual_palace_c33.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C33_TAIYI_ANNUAL_PALACE_JISHEN_V1.yaml').read_text())
def test_first_three_one_palace_roles(): assert [m.annual_taiyi(i)['palace'] for i in (1,2,3)]==[1,1,1] and [m.annual_taiyi(i)['role'] for i in (1,2,3)]==['治天','治地','治人']
def test_fourth_moves_palace_two(): assert m.annual_taiyi(4)['palace']==2
def test_skip_center_five(): assert m.annual_taiyi(13)['palace']==6 and 5 not in d()['palace_sequence']
def test_cycle_24_returns_palace9(): assert m.annual_taiyi(24)['palace']==9 and m.annual_taiyi(25)['palace']==1
def test_jishen_reverse_and_tianmu_blocked(): assert m.jishen(1)['branch']=='寅' and m.jishen(2)['branch']=='丑' and not m.tianmu_ready()
