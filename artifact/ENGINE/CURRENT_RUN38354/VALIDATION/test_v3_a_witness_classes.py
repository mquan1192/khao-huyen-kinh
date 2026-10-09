from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'SOURCE_EVIDENCE/primary_witness_v3.py'
s=importlib.util.spec_from_file_location('v3a',P); M=importlib.util.module_from_spec(s); s.loader.exec_module(M)
def test_01_direct_bytes_not_enough_without_page(): assert not M.classify_witness('DIRECT_REPOSITORY_BYTES',True,False,True)['debt_closure_eligible']
def test_02_exact_page_without_independent_not_close(): assert not M.classify_witness('DIRECT_FACSIMILE_OBJECT',True,True,False)['debt_closure_eligible']
def test_03_full_gate_can_close(): assert M.classify_witness('DIRECT_FACSIMILE_OBJECT',True,True,True)['debt_closure_eligible']
def test_04_derivative_not_direct(): assert not M.classify_witness('DERIVATIVE_PUBLISHED_FACSIMILE',True,True,True)['direct_primary_bytes']
def test_05_ocr_not_direct(): assert not M.classify_witness('OCR_TRANSCRIPTION',True,True,True)['direct_primary_bytes']
def test_06_catalog_not_direct(): assert not M.classify_witness('BIBLIOGRAPHIC_HOLDING_RECORD',True,True,True)['direct_primary_bytes']
def test_07_community_not_direct(): assert not M.classify_witness('COMMUNITY_ACCESS_REPORT',True,True,True)['direct_primary_bytes']
def test_08_unknown_fail_closed(): assert M.classify_witness('UNKNOWN',True,True,True)['fail_closed']
def test_09_direct_flag_requires_bytes(): assert not M.classify_witness('DIRECT_FACSIMILE_OBJECT',False,True,True)['direct_primary_bytes']
def test_10_matrix_six(): assert len(M.primary_witness_matrix())==6
