import importlib.util,pathlib,sys
P=pathlib.Path(__file__).parents[1]/'SEQUENCE'/'prospective_ledger_m3.py';s=importlib.util.spec_from_file_location('pl1',P);m=importlib.util.module_from_spec(s);sys.modules['pl1']=m;s.loader.exec_module(m)
def r():return m.freeze_record('abc','100','2026-01-01T00:00:00Z','M1',[(1,2,3)])
def test_freeze(): assert r()['state']=='FROZEN_BEFORE_OUTCOME'
def test_verify(): assert m.verify_record(r())
def test_hash(): assert len(r()['record_sha256'])==64
def test_missing(): assert m.freeze_record('',1,1,'M',[])['state'].startswith('BLOCKED')
def test_no_claim_score(): assert m.score_record(r(),(1,2,4),'2026-01-02T00:00:00Z','abc')['predictive_claim'] is False
