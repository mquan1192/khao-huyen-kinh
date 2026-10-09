import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'prospective_ledger_m3.py';s=importlib.util.spec_from_file_location('pl2',P);m=importlib.util.module_from_spec(s);sys.modules['pl2']=m;s.loader.exec_module(m)
def r():return m.freeze_record('abc','100','2026-01-01T00:00:00Z','M1',[(1,2,3),(4,5,6)])
def test_score(): assert m.score_record(r(),(1,2,4),'2026-01-02T00:00:00Z','abc')['max_hits']==2
def test_hash_mismatch(): assert m.score_record(r(),(1,2,3),'2026-01-02T00:00:00Z','x')['state']=='BLOCKED_DATASET_HASH_MISMATCH'
def test_time(): assert m.score_record(r(),(1,2,3),'2025-01-02T00:00:00Z','abc')['state']=='BLOCKED_CHRONOLOGY'
def test_tamper():
 x=r();x['model_id']='BAD';assert m.score_record(x,(1,2,3),'2026-01-02T00:00:00Z','abc')['state']=='BLOCKED_INVALID_FREEZE'
def test_two_scores(): assert len(m.score_record(r(),(1,2,4),'2026-01-02T00:00:00Z','abc')['scores'])==2
