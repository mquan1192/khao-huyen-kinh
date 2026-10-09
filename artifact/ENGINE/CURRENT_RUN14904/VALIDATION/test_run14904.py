from pathlib import Path
import importlib.util,pytest,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'COMPOSITION/explain_trace_c27.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def row(): return m.trace_row(input_id='a',claim_class='TRADITIONAL_RULE',profile='P',evidence_ref='witness:1',action='KEEP_COMPONENT',reason='independent component')
def test_trace_complete(): assert m.audit([row()])['complete']
def test_trace_has_no_probability(): assert m.audit([row()])['probability'] is None
def test_missing_evidence_rejected():
 with pytest.raises(ValueError):m.trace_row(input_id='a',claim_class='X',profile='P',evidence_ref='',action='KEEP_COMPONENT',reason='x')
def test_bad_action_rejected():
 with pytest.raises(ValueError):m.trace_row(input_id='a',claim_class='X',profile='P',evidence_ref='e',action='VOTE',reason='x')
def test_contract_explanation_only(): assert yaml.safe_load((R/'REGISTRIES/C27_TRACE_CONTRACT_V1.yaml').read_text())['trace_is_explanation_not_probability'] is True
