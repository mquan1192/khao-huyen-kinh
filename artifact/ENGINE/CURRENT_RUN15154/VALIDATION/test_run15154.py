from pathlib import Path
import importlib.util,pytest,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'HISTORICAL/witness_lineage_c28.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_lineage_transitive():
 e=[];m.add_edge(e,'C','B','COPIED_FROM');m.add_edge(e,'B','A','CORRECTED_FROM');assert m.ancestors(e,'C')=={'A','B'}
def test_bad_edge_rejected():
 with pytest.raises(ValueError):m.add_edge([],'a','b','SAME_AS')
def test_no_retrojection(): assert m.proves_earlier_identity([], 'later','earlier') is False
def test_correction_preserves_original(): assert m.preserve_correction('x','y')['original']=='x'
def test_registry_guard(): assert 'CANNOT_PROVE' in yaml.safe_load((R/'REGISTRIES/C28_WITNESS_LINEAGE_V1.yaml').read_text())['retrojection_guard']
