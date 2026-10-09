from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('g',R/'ORCHESTRATION/dependency_graph_v2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C24_DEPENDENCY_GRAPH_V2.yaml').read_text(encoding='utf-8'))
def test_transitive_calendar_to_empirical(): assert 'EMPIRICAL_LANE' in m.transitive('CALENDAR_MODERN')
def test_qizheng_chain(): assert m.transitive('QIZHENG_MODERN_EPHEMERIS')==['EMPIRICAL_LANE','QIZHENG_TRADITIONAL_MAPPING']
def test_connected_component_dedup(): assert len(m.components(['ZIWEI','DLR','QIMEN']))==1
def test_no_naive_vote(): assert m.naive_additive_vote_allowed() is False
def test_updated_xjbf_state(): assert '128_OF_129' in d()['nodes']['XJBF']['state']
