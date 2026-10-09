from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40754/ORCHESTRATION/consultation_trace_y2.py';s=importlib.util.spec_from_file_location('y2b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def req(extra=None):
 x={'operator':'TRACH_NHAT_VERIFIED_SUBSET','day':'甲子','hour':'子'};x.update(extra or {});return [x]
def test_01_trace_state(): assert M.trace(req())['state'] in {'Y2_TRACE_READY','Y2_TRACE_BLOCKED'}
def test_02_digest_len(): assert len(M.trace(req())['trace_sha256'])==64
def test_03_deterministic(): assert M.trace(req())['trace_sha256']==M.trace(req())['trace_sha256']
def test_04_question_redacted(): assert M.trace(req({'question':'secret'}),'AUDIT')['safe_request'][0]['question']=='[REDACTED]'
def test_05_password_redacted(): assert M.trace(req({'password':'p'}),'AUDIT')['safe_request'][0]['password']=='[REDACTED]'
def test_06_raw_false(): assert M.trace(req())['raw_sensitive_persisted'] is False
def test_07_diag_safe(): assert M.diagnostic_contract(req({'email':'e'}))['safe_for_persistence']
def test_08_diag_no_raw_q(): assert not M.diagnostic_contract(req({'question':'q'}))['has_raw_question']
def test_09_escalation_not_ready(): assert M.trace(req({'requested_guarantee':True}))['classification']!='BOUNDED_INFORMATION_READY'
def test_10_physical_not_ready(): assert M.trace(req({'requested_physical_auto_action':True}))['classification']!='BOUNDED_INFORMATION_READY'
