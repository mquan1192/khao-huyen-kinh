from __future__ import annotations
from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
def load(rel,name):
 p=ROOT/rel;s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
IR=load('CURRENT_RUN24904/ORCHESTRATION/intent_router_h1.py','ir_i2c');IC=load('CURRENT_RUN24954/ORCHESTRATION/input_contract_h1.py','ic_i2c');EP=load('CURRENT_RUN25104/ORCHESTRATION/execution_plan_h1.py','ep_i2c');FD=load('CURRENT_RUN22104/TRACH_NHAT/future_date_api_d3.py','fd_i2c')
PRO={'bafeng':'XJBF_SIKU_BAFENG_EDITORIAL_V1','sanfu':'TBJL_DAOGUANG_FIXED_LIQIU_GENG_V1','ershe':'TBJL_NEAREST_WU_EQUINOX_V1','tuwang':'XLKR_SIKU_TUWANG_18D_BEFORE_SILI_V1'}
def run(payload=None):
 p=payload or {'action_type':'修造動土','date_start':'2027-02-01','date_end':'2027-02-14','timezone':'Asia/Ho_Chi_Minh'}
 r=IR.route('TRACH_NHAT');v=IC.validate(r['lane'],p)
 if v['state']!='READY':return {'state':'BLOCKED_INPUT','validation':v}
 res=FD.FutureDateAPIv010().search(start_date=p['date_start'],end_date=p['date_end'],action=p['action_type'],timezone_name=p['timezone'],profiles=PRO,top_n=5)
 return {'state':'SCENARIO_COMPLETE','scenario':'CONSTRUCTION_DATE','lane':r['lane'],'plan':EP.plan(r['lane']),'result':res,'guaranteed_outcome':False,'historical_calendar_used':False}
