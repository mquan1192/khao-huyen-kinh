import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2]; sys.path[:0]=[str(R/'CURRENT_RUN4604'/'ADAPTERS'),str(R/'CURRENT_RUN4604'/'SEQUENCE')]
from calendar_ganzhi_adapter import *
from experiment_runner import *
from event_morphology import *
def test_01_profile_required():
    try: resolve_day_ganzhi('2026-09-09',profile='')
    except ValueError: pass
    else: assert False
def test_02_modern_resolves(): assert resolve_day_ganzhi('2026-09-09',profile='MODERN_CIVIL_MIDNIGHT_LOCAL_V1').status=='RESOLVED'
def test_03_historical_blocks(): assert resolve_day_ganzhi('1900-01-01',profile='MODERN_CIVIL_MIDNIGHT_LOCAL_V1',historical=True).status=='BLOCKED_RETROJECTION'
def test_04_unknown_profile(): assert resolve_day_ganzhi('2026-09-09',profile='X').status=='UNRESOLVED_PROFILE'
def test_05_wf_count(): assert len(walk_forward([1,1,1,1],min_train=2,predictor=lambda x:x[-1]))==2
def test_06_wf_train_only():
    seen=[]; walk_forward([1,2,3],min_train=1,predictor=lambda x:(seen.append(len(x)) or x[-1])); assert seen==[1,2]
def test_07_wf_score(): assert [x.score for x in walk_forward([1,1,2],min_train=1,predictor=lambda x:x[-1])]==[1.0,0.0]
def test_08_append():
    l=[]; append_trial(l,{'trial_id':'a','dataset_fingerprint':'f','frozen_spec':{},'result':{}}); assert len(l)==1
def test_09_duplicate_blocks():
    l=[{'trial_id':'a'}]
    try: append_trial(l,{'trial_id':'a','dataset_fingerprint':'f','frozen_spec':{},'result':{}})
    except ValueError: pass
    else: assert False
def test_10_gaps(): assert rolling_gaps([2,5,9])==(3,4)
def test_11_profile_descriptive(): assert descriptive_event_profile([2,5])['claim']=='DESCRIPTIVE_ONLY'
def test_12_empty_profile(): assert descriptive_event_profile([])['mean_gap'] if 'mean_gap' in descriptive_event_profile([]) else None is None
