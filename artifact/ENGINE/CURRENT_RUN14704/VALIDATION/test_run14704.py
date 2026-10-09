from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'COMPOSITION/dependency_graph_c27.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_shared_work_same_component():
 n=[{'id':'a','work':'W'},{'id':'b','work':'W'}];assert m.connected_components(n)==[('a','b')]
def test_distinct_evidence_separates():
 n=[{'id':'a','work':'W1'},{'id':'b','work':'W2'}];assert m.independent_unit_count(n)==2
def test_transitive_dependency():
 n=[{'id':'a','work':'W','profile':'P1'},{'id':'b','work':'W','profile':'P2'},{'id':'c','work':'X','profile':'P2'}];assert m.independent_unit_count(n)==1
def test_dataset_dependency_counts():
 n=[{'id':'a','dataset':'D'},{'id':'b','dataset':'D'}];assert m.independent_unit_count(n)==1
def test_majority_vote_prohibited():
 d=yaml.safe_load((R/'REGISTRIES/C27_DEPENDENCY_GRAPH_V1.yaml').read_text());assert d['majority_vote_across_nodes']=='PROHIBITED'
