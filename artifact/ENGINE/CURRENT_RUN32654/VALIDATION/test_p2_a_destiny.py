import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'ORCHESTRATION'))
import operator_closure_p2 as P

def test_01_ziwei_missing(): assert P.ziwei_timing({})['state']=='MISSING_YEAR_PALACE'
def test_02_ziwei_bounded(): assert P.ziwei_timing({'year_palace':'命宮'})['state']=='BOUNDED_TIMING_SIGNAL'
def test_03_ziwei_no_probability(): assert P.ziwei_timing({'year_palace':'命宮'})['probability'] is None
def test_04_ziwei_no_guarantee(): assert P.ziwei_timing({'year_palace':'命宮'})['guaranteed_outcome'] is False
def test_05_ziwei_overclaim_blocked(): assert P.ziwei_timing({'year_palace':'命宮','claim_tags':['GUARANTEED_EVENT']})['state']=='BLOCKED_OVERCLAIM'
def test_06_bazi_missing(): assert P.bazi_timing({})['state']=='MISSING_INPUT'
def test_07_bazi_invalid_pillar(): assert P.bazi_timing({'month_pillar':'BAD','direction':'FORWARD'})['state']=='INVALID_MONTH_PILLAR'
def test_08_bazi_missing_natal(): assert P.bazi_timing({'month_pillar':'甲子','direction':'FORWARD'})['state']=='MISSING_NATAL_PROFILE'
def test_09_bazi_ready_profile():
 x=P.bazi_timing({'month_pillar':'甲子','direction':'FORWARD','natal_profile':{'profile_id':'N1','favorable_tokens':['WOOD']},'dayun_tokens':['WOOD'],'liunian_tokens':['WOOD']}); assert x['state']=='COMPOUND_SUPPORT_SIGNAL'
def test_10_bazi_no_universal_yongshen():
 x=P.bazi_timing({'month_pillar':'甲子','direction':'FORWARD','natal_profile':{'profile_id':'N1','favorable_tokens':['WOOD']}}); assert x['universal_yongshen_used'] is False
