from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('g',R/'ORCHESTRATION/resilience_gate_v2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_missing(): assert m.evaluate(required_present=False)['status']=='MISSING_UNVERIFIED'
def test_corrupt(): assert m.evaluate(source_integrity=False)['status']=='QUARANTINE_SOURCE'
def test_partial_table(): assert m.evaluate(table_complete=False)['status']=='BLOCK_FULL_YEAR_CAPABILITY'
def test_dependency_unavailable(): assert m.evaluate(dependency_available=False)['status']=='BLOCK_DEPENDENT_OPERATOR'
def test_no_silent_fallback(): assert m.evaluate(fallback_ok=False)['status']=='STOP_FALLBACK_CHAIN' and m.silent_fallback_allowed() is False
