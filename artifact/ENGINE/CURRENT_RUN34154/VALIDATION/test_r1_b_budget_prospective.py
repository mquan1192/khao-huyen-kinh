from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
L=load('r1lab_b',R/'CURRENT_RUN34154/SEQUENCE/benchmark_lab_r1.py')
B=load('r1budget_b',R/'CURRENT_RUN34154/SEQUENCE/budget_matched_benchmark_r1.py')
LED=load('r1ledger_b',R/'CURRENT_RUN30254/SEQUENCE/prospective_ledger_m3.py')
def ds(id='D'): return L.freeze_dataset({'dataset_id':id,'provenance':'FIXTURE','rows':[[i] for i in range(60)],'real_dataset':False,'immutable':True})
def kwargs(): return {'universe':range(1,11),'k':3,'actual':[1,2,3],'model_candidates':[(1,2,4),(1,2,3),(7,8,9)],'repeats':40,'seed':7}
def test_01_no_candidates_blocked(): assert B.evaluate(range(1,10),3,[1,2,3],[])['state']=='BLOCKED_NO_MODEL_CANDIDATES'
def test_02_budget_exactly_matched():
 o=B.evaluate(**kwargs()); assert o['candidate_budget_model']==o['candidate_budget_null']==3 and o['budget_matched'] is True
def test_03_seed_deterministic(): assert B.evaluate(**kwargs())['null_tail_fraction']==B.evaluate(**kwargs())['null_tail_fraction']
def test_04_not_statistical_pvalue_claim(): assert B.evaluate(**kwargs())['statistical_p_value_claim'] is False and B.evaluate(**kwargs())['predictive_claim'] is False
def test_05_model_best_hits_known(): assert B.evaluate(**kwargs())['model_best_hits']==3
def test_06_freeze_record_missing_blocked(): assert LED.freeze_record('', 'C','T','M',[])['state']=='BLOCKED_MISSING_INPUT'
def test_07_prospective_freeze_verifies():
 r=L.prospective_freeze(ds(),'2026-01-01','2026-01-02','M1',[(1,2,3)]); assert r['state']=='FROZEN_BEFORE_OUTCOME' and LED.verify_record(r)
def test_08_prospective_score_ready():
 d=ds(); r=L.prospective_freeze(d,'2026-01-01','2026-01-02','M1',[(1,2,3)]); assert L.prospective_score(d,r,[1,2,8],'2026-01-03')['state']=='SCORED_PROSPECTIVE'
def test_09_dataset_hash_mismatch_blocked():
 a=ds('A'); b=ds('B'); r=L.prospective_freeze(a,'2026-01-01','2026-01-02','M1',[(1,2,3)]); assert L.prospective_score(b,r,[1,2,3],'2026-01-03')['state']=='BLOCKED_DATASET_HASH_MISMATCH'
def test_10_chronology_blocked():
 d=ds(); r=L.prospective_freeze(d,'2026-01-01','2026-01-02','M1',[(1,2,3)]); assert L.prospective_score(d,r,[1,2,3],'2026-01-01')['state']=='BLOCKED_CHRONOLOGY'
