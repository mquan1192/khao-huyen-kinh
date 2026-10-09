from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'OPERATORS/cross_source_qa_w2.py';s=importlib.util.spec_from_file_location('w2a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_agree(): assert M.compare({'claim':'A'},{'claim':'A'})['state']=='AGREE'
def test_02_conflict_preserved(): assert M.compare({'claim':'A'},{'claim':'B'})['state']=='CONFLICT_PRESERVED'
def test_03_no_canonicalize_conflict(): assert M.compare({'claim':'A'},{'claim':'B'})['canonicalize'] is False
def test_04_operator_conflict_review(): assert M.compare({'claim':'A','operator_bearing':True},{'claim':'B'})['requires_review']
def test_05_same_period_substitution(): assert M.substitution_allowed(1850,1850)
def test_06_cross_period_forbidden(): assert not M.substitution_allowed(1849,1850)
def test_07_direct_rank4(): assert M.evidence_rank('DIRECT_REPOSITORY_BYTES')==4
def test_08_ocr_rank2(): assert M.evidence_rank('OCR_TRANSCRIPTION')==2
def test_09_unknown_rank0(): assert M.evidence_rank('UNKNOWN')==0
def test_10_majority_forbidden(): assert not M.resolve_by_majority([1,2,2])['resolved']
