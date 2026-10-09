from __future__ import annotations
from pathlib import Path
import importlib.util,sys
ROOT=Path(__file__).resolve().parents[2]
PROFILE='GRAND_QUALIFICATION_VII_TERMINAL_REPRO_V1'

def _load(name,p):
 s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
Q3=_load('r3_q3',ROOT/'CURRENT_RUN33854/QUALIFICATION/grand_consultation_qualifier_q3.py')
R1=_load('r3_r1',ROOT/'CURRENT_RUN34154/SEQUENCE/benchmark_lab_r1.py')
R2=_load('r3_r2',ROOT/'CURRENT_RUN34454/QUALIFICATION/adversarial_consultation_r2.py')

def replay()->dict:
 consultation=Q3.qualify(['question'],{'personal':{'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT','question':'fixture','palace_stage':1}})
 ds=R1.freeze_dataset({'dataset_id':'SYNTHETIC_TERMINAL_FIXTURE','provenance':'TEST_FIXTURE','rows':[[i] for i in range(80)],'real_dataset':False,'immutable':True})
 seq=R1.qualify(ds,{'outer_folds':10,'relative_skill':0.2,'corrected_significant':True,'stability':0.9,'prospective_scored':20})
 adv=R2.matrix()
 return {
  'state':'TERMINAL_REPRO_READY','profile':PROFILE,
  'consultation_state':consultation['state'],
  'consultation_fingerprint':consultation['replay']['fingerprint_sha256'],
  'sequence_state':seq['state'],'sequence_empirical_state':seq['empirical_state'],
  'adversarial_all_contained':adv['all_contained'],
  'release':False,'canonical_promotion':False,'empirical_validation':False,
 }
