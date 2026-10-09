from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/c35_closure.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C35_FENGSHUI_EVIDENCE_CLOSURE_V1.yaml').read_text())
def test_fengshui_profile_specific(): assert m.capability()['feng_shui'].startswith('PROFILE_SPECIFIC_PARTIAL')
def test_evidence_graph_contract_full(): assert m.capability()['evidence_graph']=='FULL_FOR_PROVENANCE_CONTRACT'
def test_conflict_preserved(): assert 'ZHAIJING_24_LABEL_vs_26_LITERAL_TOKENS' in m.conflicts()
def test_no_generic_engine(): assert m.generic_fengshui_allowed() is False and d()['generic_engine'] is False
def test_empirical_unchanged(): assert m.empirical_state()=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
