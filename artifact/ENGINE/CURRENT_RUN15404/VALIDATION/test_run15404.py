from pathlib import Path
import importlib.util,pytest,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'EMPIRICAL/null_dependency_c29.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_groups_dependent(): assert m.dependency_groups([{'id':'a','dependency_group':'g'},{'id':'b','dependency_group':'g'}])=={'g':['a','b']}
def test_uniform(): assert m.uniform_probability(2,10)==0.2
def test_comparison_gate(): assert not m.ready_for_comparison(dependency_audited=True,null_baseline='',metric='logloss')
def test_ranking_not_probability():
 with pytest.raises(ValueError):m.ranking_to_probability(.9)
def test_contract_false(): assert yaml.safe_load((R/'REGISTRIES/C29_NULL_DEPENDENCY_CONTRACT_V1.yaml').read_text())['ranking_score_is_probability'] is False
