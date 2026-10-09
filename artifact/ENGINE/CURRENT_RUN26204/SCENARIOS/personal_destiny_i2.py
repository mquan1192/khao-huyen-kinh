from __future__ import annotations
from pathlib import Path
import importlib.util,sys
ROOT=Path(__file__).resolve().parents[2]
def load(rel,name):
 p=ROOT/rel;s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
IR=load('CURRENT_RUN24904/ORCHESTRATION/intent_router_h1.py','ir_i2d');IC=load('CURRENT_RUN24954/ORCHESTRATION/input_contract_h1.py','ic_i2d');PR=load('CURRENT_RUN23004/ORCHESTRATION/personal_divination_router_e3.py','pr_i2d');ZI=load('CURRENT_RUN22254/ZIWEI/interpretation_engine_e1.py','zi_i2d');ZT=load('CURRENT_RUN22304/ZIWEI/timing_overlay_e1.py','zt_i2d');BR=load('CURRENT_RUN22704/BAZI/profile_router_e2.py','br_i2d');BE=load('CURRENT_RUN22754/BAZI/personal_envelope_e2.py','be_i2d')
def run(payload=None):
 p=payload or {'birth_datetime':'1990-05-12T10:30:00','timezone':'Asia/Ho_Chi_Minh','birth_place_or_calendar_profile':'MODERN_VN','focus':'CAREER'}
 lane=IR.route('DESTINY');v=IC.validate(lane['lane'],p)
 if v['state']!='READY':return {'state':'BLOCKED_INPUT','validation':v}
 rr=PR.route('DESTINY',has_birth=True)
 sig={'命宮':{'status':'PROVIDED','signals':['bounded-demo-signal'],'provenance':['ZIWEI_PROFILE']},'身主':{'status':'PROVIDED','signals':['bounded-demo-signal']},'三方':{'status':'PROVIDED','signals':['bounded-demo-signal']},'福德':{'status':'PROVIDED','signals':['bounded-demo-signal']},'family':{'status':'UNRESOLVED_INTERPRETATION','signals':[]},'grade_predicates':{}}
 z=ZI.interpret_structural(sig).value
 t=ZT.timing_overlay(month_palace=3,lunar_day=10,time_index=5,leap_policy='AS_ORIGINAL_MONTH',late_zi_policy='SAME_CIVIL_DAY')
 b1=BR.route('ZIPING_MONTH_COMMAND_V1',{'focus':p.get('focus')});b2=BR.route('DITIANSUI_STRENGTH_V1',{'focus':p.get('focus')});b=BE.build([b1,b2],p.get('focus','GENERAL'))
 return {'state':'SCENARIO_COMPLETE','scenario':'PERSONAL_DESTINY','lane':lane['lane'],'methods':rr['methods'],'ziwei':z,'timing':t,'bazi':b,'majority_vote':False,'guaranteed_outcome':False,'claim_boundary':'TRADITIONAL_INTERPRETATION_NOT_EMPIRICAL_FORECAST'}
