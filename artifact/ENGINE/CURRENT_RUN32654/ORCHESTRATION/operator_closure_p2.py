from __future__ import annotations
from pathlib import Path
import importlib.util, sys

ROOT=Path(__file__).resolve().parents[2]

def _load(name,path):
    spec=importlib.util.spec_from_file_location(name,path)
    mod=importlib.util.module_from_spec(spec); sys.modules[name]=mod; spec.loader.exec_module(mod); return mod

P1=_load('p2_p1',ROOT/'CURRENT_RUN32354/ORCHESTRATION/practical_source_operator_gate_p1.py')
ZW=_load('p2_zw',ROOT/'CURRENT_RUN27704/ZIWEI/annual_three_direction_k1.py')
ZW_HALF=_load('p2_zw_half',ROOT/'CURRENT_RUN27754/ZIWEI/north_south_half_period_k1.py')
ZW_GUARD=_load('p2_zw_guard',ROOT/'CURRENT_RUN27804/ZIWEI/timing_advice_guard_k1.py')
BZ_PILLAR=_load('p2_bz_pillar',ROOT/'CURRENT_RUN28004/BAZI/dayun_pillars_k2.py')
BZ_XY=_load('p2_bz_xy',ROOT/'CURRENT_RUN28054/BAZI/xingyun_profile_k2.py')
BZ_OVER=_load('p2_bz_over',ROOT/'CURRENT_RUN28104/BAZI/dayun_liunian_overlay_k2.py')
LY=_load('p2_ly',ROOT/'CURRENT_RUN28304/LIUYAO/shi_ying_dynamic_k3.py')
FUSHEN=_load('p2_fushen',ROOT/'CURRENT_RUN28354/LIUYAO/fushen_k3.py')
DIV=_load('p2_div',ROOT/'CURRENT_RUN28404/ORCHESTRATION/event_divination_synthesis_k3.py')
FS=_load('p2_fs',ROOT/'CURRENT_RUN29354/ORCHESTRATION/fengshui_v2_advisory_l3.py')

PROFILE='LR_P_P2_OPERATOR_CLOSURE_V1'

def date_hour(payload:dict):
    if not all(payload.get(k) for k in ('start_date','end_date','action')):
        return {'state':'MISSING_INPUT','missing':[k for k in ('start_date','end_date','action') if not payload.get(k)],'profile':PROFILE}
    return P1.search_dates_safe(start_date=payload['start_date'],end_date=payload['end_date'],action=payload['action'],timezone_name=payload.get('timezone','Asia/Ho_Chi_Minh'),user_constraints=payload.get('user_constraints'))

def ziwei_timing(payload:dict):
    if not payload.get('year_palace'):
        return {'state':'MISSING_YEAR_PALACE','profile':'ZIWEI_QUANSHU_TIMING_K1'}
    base=ZW.evaluate(payload['year_palace'],payload.get('trine_signals'),payload.get('opposite'))
    if payload.get('year_polarity') is not None or payload.get('sex') is not None:
        half=ZW_HALF.classify(str(payload.get('year_polarity','')),str(payload.get('sex','')),payload.get('limit_kind','DA_XIAN'))
    else:
        half={'state':'NOT_REQUESTED','profile':'ZIWEI_QUANSHU_TIMING_K1'}
    guarded=ZW_GUARD.guard({'state':base['state'],'tags':payload.get('claim_tags',[]),'text':payload.get('text','')})
    return {'state':'BOUNDED_TIMING_SIGNAL' if guarded['state']=='READY_BOUNDED' else guarded['state'],'profile':'ZIWEI_QUANSHU_TIMING_K1','annual':base,'half_period':half,'guard':guarded,'probability':None,'guaranteed_outcome':False}

def bazi_timing(payload:dict):
    if not payload.get('month_pillar') or not payload.get('direction'):
        return {'state':'MISSING_INPUT','profile':'BAZI_TIMING_OVERLAY_K2'}
    seq=BZ_PILLAR.progress(payload['month_pillar'],payload['direction'],payload.get('count',8))
    if seq['state']!='READY': return seq
    natal=payload.get('natal_profile') or {}
    if not natal.get('profile_id'):
        return {'state':'MISSING_NATAL_PROFILE','profile':'ZIPING_ZHENQUAN_XINGYUN_K2','dayun_sequence':seq}
    dy=BZ_XY.evaluate(payload.get('dayun_tokens',[]),natal)
    ly=BZ_XY.evaluate(payload.get('liunian_tokens',[]),natal)
    over=BZ_OVER.overlay(dy,ly)
    return {'state':over['state'],'profile':'BAZI_TIMING_OVERLAY_K2','dayun_sequence':seq,'dayun':dy,'liunian':ly,'overlay':over,'probability':None,'guaranteed_outcome':False,'universal_yongshen_used':False}

def liuyao_event(payload:dict):
    if 'palace_stage' not in payload:
        return {'state':'MISSING_PALACE_STAGE','profile':'ZENSHAN_BUYI_MAIN_K3'}
    sy=LY.shi_ying(payload['palace_stage'])
    if sy['state']!='READY': return sy
    if payload.get('lines') is not None:
        ch=LY.change_lines(payload['lines'],payload.get('moving_lines',[]))
        if ch['state']!='READY': return ch
    else:
        ch={'state':'NOT_REQUESTED','profile':'ZENSHAN_BUYI_MAIN_K3'}
    primary={'state':payload.get('primary_state','BOUNDED_EVENT_SIGNAL'),'shi_ying':sy,'change':ch}
    synth=DIV.synthesize('LIUYAO',primary,payload.get('corroboration'))
    synth['witness_profile']='ZENSHAN_BUYI_MAIN_K3'
    synth['later_editorial_addition_auto_merged']=False
    return synth

def fushen(payload:dict):
    if not payload.get('useful_kin'):
        return {'state':'MISSING_USEFUL_KIN','profile':'ZENSHAN_BUYI_MAIN_K3'}
    return FUSHEN.locate(payload['useful_kin'],payload.get('current_lines',[]),payload.get('palace_pure_lines',[]))

def fengshui(payload:dict):
    if not payload.get('family'):
        return {'state':'MISSING_FAMILY','profile':PROFILE}
    out=FS.advise(payload)
    out['auto_execute']=out.get('state')=='BOUNDED_FENGSHUI_V2_L1' and payload.get('family')=='BAT_TRACH'
    if payload.get('family') in {'SAN_HE','XUAN_KONG','FLYING_STAR'}:
        out['auto_execute']=False
    return out

def contract_matrix():
    return {
      'date_hour':{'executable':True,'profile':'MODERN_VIETNAM_FUTURE_DATE_XJBF_J3','historical_fallback':False},
      'ziwei_timing':{'executable':True,'profile':'ZIWEI_QUANSHU_TIMING_K1','empirical_forecast':False},
      'bazi_timing':{'executable':True,'profile':'BAZI_TIMING_OVERLAY_K2','universal_yongshen':False},
      'liuyao_event':{'executable':True,'profile':'ZENSHAN_BUYI_MAIN_K3','witness_auto_merge':False},
      'fengshui_bat_trach':{'executable':True,'profile':'FENGSHUI_V2_L1'},
      'fengshui_san_he':{'executable':False,'state':'INTERPRETIVE_ONLY_OR_REVIEW_REQUIRED'},
      'fengshui_xuan_kong':{'executable':False,'state':'SEMANTIC_ONLY_OR_BLOCKED_BY_EPOCH_PROFILE'},
    }
