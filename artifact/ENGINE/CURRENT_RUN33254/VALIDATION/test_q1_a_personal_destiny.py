from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load(n,p):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
C=load('q1ctx_t',R/'CURRENT_RUN33254/ORCHESTRATION/personal_context_q1.py')
D=load('q1dest_t',R/'CURRENT_RUN33254/ORCHESTRATION/destiny_timing_synthesis_q1.py')

def base(): return {'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','birth_time_precision':'EXACT'}
def zw(): return {'year_palace':'命宮','trine_signals':[{'state':'FAVORABLE'},{'state':'FAVORABLE'}],'opposite':{'state':'UNRESOLVED'}}
def bz(): return {'month_pillar':'甲子','direction':'FORWARD','natal_profile':{'profile_id':'Q1','favorable_tokens':['WOOD'],'unfavorable_tokens':['METAL']},'dayun_tokens':['WOOD'],'liunian_tokens':['METAL']}

def test_01_missing_birth(): assert C.build({'timezone':'Z'})['state']=='MISSING_INPUT'
def test_02_missing_timezone(): assert C.build({'birth_datetime':'X'})['missing']==['timezone']
def test_03_exact_context(): assert C.build(base())['state']=='PERSONAL_CONTEXT_READY'
def test_04_day_only_uncertainty(): assert C.build({**base(),'birth_time_precision':'DAY_ONLY'})['timing_precision_cap']=='DAY_LEVEL_ONLY'
def test_05_invalid_precision(): assert C.build({**base(),'birth_time_precision':'MINUTEISH'})['state']=='INVALID_BIRTH_TIME_PRECISION'
def test_06_single_ziwei(): assert D.synthesize({**base(),'ziwei':zw()})['state']=='SINGLE_PROFILE_SIGNAL_READY'
def test_07_single_bazi(): assert D.synthesize({**base(),'bazi':bz()})['lanes']['BAZI']['profile']=='BAZI_TIMING_OVERLAY_K2'
def test_08_both_preserved():
 o=D.synthesize({**base(),'ziwei':zw(),'bazi':bz()}); assert o['state']=='MULTI_PROFILE_SIGNALS_PRESERVED' and set(o['lanes'])=={'ZIWEI','BAZI'}
def test_09_hour_blocked_when_uncertain(): assert D.synthesize({**base(),'birth_time_precision':'HOUR_UNKNOWN','requested_granularity':'HOUR','ziwei':zw()})['state']=='INPUT_UNCERTAINTY_REVIEW_REQUIRED'
def test_10_no_cross_profile_vote():
 o=D.synthesize({**base(),'ziwei':zw(),'bazi':bz()}); assert o['majority_vote'] is False and o['cross_profile_merge'] is False and o['probability'] is None
