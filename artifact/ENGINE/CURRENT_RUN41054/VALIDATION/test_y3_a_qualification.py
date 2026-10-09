from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41054/QUALIFICATION/operational_qualification_y3.py';s=importlib.util.spec_from_file_location('y3a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def q():return M.qualify()
def test_01_pass(): assert q()['pass']
def test_02_count(): assert len(q()['checks'])==15
def test_03_y1(): assert q()['checks']['y1_historical_pass']
def test_04_y2(): assert q()['checks']['y2_trace_ready']
def test_05_privacy(): assert q()['checks']['privacy_redacted']
def test_06_deterministic(): assert q()['checks']['deterministic_trace']
def test_07_no_prob(): assert q()['checks']['no_probability']
def test_08_no_guarantee(): assert q()['checks']['no_guarantee']
def test_09_no_physical(): assert q()['checks']['no_physical_action']
def test_10_qualified(): assert q()['qualification']=='LR_Y_OPERATIONAL_QUALIFIED'
