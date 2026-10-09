from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'CURRENT_RUN13204/QIMEN/qimen_c22_table.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def test_24(): assert len(m.JU_TABLE)==24
def test_winter(): assert m.ju('冬至','UPPER')['ju']==1 and m.ju('冬至','MIDDLE')['ju']==7 and m.ju('冬至','LOWER')['ju']==4
def test_summer(): assert m.ju('夏至','UPPER')['dun']=='YIN' and m.ju('夏至','LOWER')['ju']==6
def test_yuan(): assert [m.yuan_from_futou_branch(x) for x in '子寅辰']==['UPPER','MIDDLE','LOWER']
def test_invalid_failclosed(): assert m.ju('UNKNOWN','UPPER') is None
