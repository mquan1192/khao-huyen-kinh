from pathlib import Path
import importlib.util,pytest,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'COMPOSITION/composition_policy_c27.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_compatible_same_class(): assert m.compatible('TRADITIONAL_RULE','TRADITIONAL_RULE')
def test_traditional_not_astronomical(): assert not m.compatible('TRADITIONAL_RULE','ASTRONOMICAL_FACT')
def test_component_conflict(): assert m.component_summary([{'claim_class':'TRADITIONAL_RULE'},{'claim_class':'ASTRONOMICAL_FACT'}])['state']=='CLAIM_CLASS_CONFLICT'
def test_probability_block():
 with pytest.raises(ValueError):m.votes_to_probability([1,1,0])
def test_policy_no_majority(): assert 'NO_NAIVE_MAJORITY_VOTE' in yaml.safe_load((R/'REGISTRIES/C27_COMPOSITION_POLICY_V1.yaml').read_text())['rules']
