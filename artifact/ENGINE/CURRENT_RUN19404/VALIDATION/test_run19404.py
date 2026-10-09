from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/final_release_gate.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_gate_ready(): assert m.gate()['status']=='FINAL_RELEASE_GATE_PASS'
def test_p0_blocks(): assert 'P0_ZERO' in m.gate(p0=1)['failed']
def test_p1_blocks(): assert 'ENABLED_P1_ZERO' in m.gate(enabled_p1=1)['failed']
def test_guardian_blocks(): assert 'GUARDIAN' in m.gate(guardian=False)['failed']
def test_empirical_overclaim_blocks(): assert 'NO_EMPIRICAL_OVERCLAIM' in m.gate(empirical_claim=True)['failed']
