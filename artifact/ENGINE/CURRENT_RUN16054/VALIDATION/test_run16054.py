from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'DLR/dlr_witness_gate_c31.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C31_DLR_WITNESS_RECOVERY_V1.yaml').read_text())
def test_direct_volume_span(): assert m.witness_span(7)['section']=='課經集一'
def test_unknown_volume_none(): assert m.witness_span(13) is None
def test_rule_body_candidate_needs_body(): assert m.operator_candidate(12,True)['state']=='RULE_BODY_CANDIDATE' and m.operator_candidate(12,False)['state']=='SOURCE_SPAN_ONLY'
def test_universal_claims_blocked(): assert not m.universal_64ke_ready() and not m.universal_100bifa_ready()
def test_numbering_conflict_preserved(): assert '第五二' in d()['notable_conflict'] and d()['operator_status']=='PARTIAL'
