from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'OPERATORS/cross_source_qa_w2.py';s=importlib.util.spec_from_file_location('w2b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def C(): return M.current_conflicts()
def test_01_five_conflicts(): assert len(C())==5
def test_02_trach_unresolved(): assert C()['trach_nhat_glyph']=='UNRESOLVED_EXACT_PAGE_GLYPH'
def test_03_jielan_variants(): assert C()['jielan_imprint']=='UNRESOLVED_VARIANTS_PRESERVED'
def test_04_sanhe_preserved(): assert C()['san_he_profile']=='CONFLICT_PRESERVED'
def test_05_xk_named(): assert C()['xuan_kong_profile']=='NAMED_PROFILE_BOUNDARY_PRESERVED'
def test_06_calendar_no_sub(): assert C()['calendar_period']=='CROSS_PERIOD_SUBSTITUTION_FORBIDDEN'
def test_07_majority_reason(): assert 'FORBIDDEN' in M.resolve_by_majority(['A','B'])['reason']
def test_08_derivative_lower_than_direct(): assert M.evidence_rank('DERIVATIVE_PUBLISHED_FACSIMILE') < M.evidence_rank('DIRECT_FACSIMILE_OBJECT')
def test_09_community_low(): assert M.evidence_rank('COMMUNITY_ACCESS_REPORT')==1
def test_10_rank_not_resolution(): assert M.compare({'claim':'A','kind':'DIRECT_REPOSITORY_BYTES'},{'claim':'B','kind':'OCR_TRANSCRIPTION'})['state']=='CONFLICT_PRESERVED'
