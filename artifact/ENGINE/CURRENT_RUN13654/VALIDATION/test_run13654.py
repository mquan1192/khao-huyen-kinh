from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
s=importlib.util.spec_from_file_location('g',R/'XJBF/conflict_gate_c23.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/XJBF_PROFILE_CONFLICTS_C23_V2.yaml').read_text(encoding='utf-8'))
def test_sanhe_requires_profile(): assert m.route('XJBF_SANHE_MONTH12')['status']=='BLOCKED_PROFILE_SELECTION'
def test_named_sanhe_profile(): assert m.route('XJBF_SANHE_MONTH12','TRANSMITTED_TABLE')['status']=='PROFILE_ISOLATED'
def test_unknown_profile_rejected(): assert m.route('XJBF_TIANXI','MAJORITY')['status']=='UNKNOWN_PROFILE'
def test_yandui_liuyi_split(): assert len(next(x for x in d()['conflicts'] if x['id']=='XJBF_YANDUI_LIUYI')['profiles'])==2
def test_no_canonical_selection(): assert d()['canonical_selection'] is False
