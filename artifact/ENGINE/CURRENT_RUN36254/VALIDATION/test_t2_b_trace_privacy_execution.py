from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t2b',R/'CURRENT_RUN36254/ORCHESTRATION/source_backed_consultation_bridge_t2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def req(): return [{'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'甲子','name':'Alice','email':'a@example.com'}]
def test_01_audit_redacts_name(): assert M.consult(req(),mode='AUDIT')['safe_request'][0]['name']=='[REDACTED]'
def test_02_audit_redacts_email(): assert M.consult(req(),mode='AUDIT')['safe_request'][0]['email']=='[REDACTED]'
def test_03_raw_sensitive_not_persisted(): assert M.consult(req())['raw_sensitive_persisted'] is False
def test_04_trace_deterministic(): assert M.consult(req())['deterministic_trace_sha256']==M.consult(req())['deterministic_trace_sha256']
def test_05_ready_count(): assert M.consult(req())['ready_count']==1
def test_06_blocked_count_zero(): assert M.consult(req())['blocked_count']==0
def test_07_execution_gate_ready_info_only():
 g=M.execution_gate(M.consult(req())); assert g['informational_operator_dispatch'] is True and g['physical_action_dispatch'] is False
def test_08_execution_gate_blocks_review_batch():
 g=M.execution_gate(M.consult([{'domain':'historical_calendar','operation':'convert'}])); assert g['state']=='BATCH_EXECUTION_BLOCKED'
def test_09_no_probability(): assert M.consult(req())['probability'] is None
def test_10_no_empirical_validation(): assert M.consult(req())['empirical_validation'] is False
