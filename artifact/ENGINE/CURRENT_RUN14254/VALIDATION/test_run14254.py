from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/high_debt_gate_c25.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C25_HIGH_DEBT_CLOSURE_MAP_V1.yaml').read_text(encoding='utf-8'))
def test_ziwei_partial(): assert d()['domains']['ZIWEI']['state'].startswith('PARTIAL')
def test_dlr_open(): assert len(d()['domains']['DLR']['open'])>=3
def test_taiyi_open(): assert 'upstream stage composition' in d()['domains']['TAIYI']['open']
def test_honest_gate(): assert m.state_is_honest('FULL',['x']) is False
def test_next_operator(): assert m.next_allowed(['x'])=='OPERATOR_COMPLETION'
