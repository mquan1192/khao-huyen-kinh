from pathlib import Path
import importlib.util,yaml
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40754/ORCHESTRATION/consultation_trace_y2.py';s=importlib.util.spec_from_file_location('y2c',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def y(): return yaml.safe_load((ROOT/'CURRENT_RUN40754/REGISTRIES/CONSULTATION_TRACE_RUN40754.yaml').read_text())
def test_01_phase(): assert y()['phase']=='LR_Y_Y2_CONSULTATION_TRACE_HARDENING'
def test_02_privacy(): assert y()['privacy']=='REDACT_BEFORE_TRACE'
def test_03_raw_false(): assert y()['raw_sensitive_persisted'] is False
def test_04_no_probability(): assert y()['probability'] is None
def test_05_no_guarantee(): assert y()['guaranteed_outcome'] is False
def test_06_no_physical(): assert y()['physical_action_dispatch'] is False
def test_07_release_none(): assert y()['release_action']=='NONE'
def test_08_no_canonical(): assert y()['canonical_promotion'] is False
def test_09_next_unopened(): assert y()['run40755']=='UNOPENED'
def test_10_audit_redacts(): assert M.trace([{'question':'q'}],'AUDIT')['safe_request'][0]['question']=='[REDACTED]'
