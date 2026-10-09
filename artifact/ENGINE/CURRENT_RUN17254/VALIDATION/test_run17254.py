from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'EVIDENCE/evidence_graph_v3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_empty_incomplete(): assert len(m.qualify({})['missing'])==9
def test_full_chain_complete(): assert m.qualify({k:k for k in m.CHAIN})['capability_eligible']
def test_missing_passage_blocks():
 n={k:k for k in m.CHAIN};n['PASSAGE']=None;assert not m.qualify(n)['capability_eligible']
def test_edges_full_eight(): assert len(m.dependency_edges({k:k for k in m.CHAIN}))==8
def test_index_not_exec(): assert m.source_indexed_is_executable({'WORK':'x','WITNESS':'y'}) is False
