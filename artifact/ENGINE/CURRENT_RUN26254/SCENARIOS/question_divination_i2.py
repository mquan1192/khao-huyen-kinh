from __future__ import annotations
from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
def load(rel,name):
 p=ROOT/rel;s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
IR=load('CURRENT_RUN24904/ORCHESTRATION/intent_router_h1.py','ir_i2q');IC=load('CURRENT_RUN24954/ORCHESTRATION/input_contract_h1.py','ic_i2q');PR=load('CURRENT_RUN23004/ORCHESTRATION/personal_divination_router_e3.py','pr_i2q');ME=load('CURRENT_RUN22804/ADAPTERS/meihua_body_use_e3.py','me_i2q');UG=load('CURRENT_RUN22904/LIUYAO/useful_god_e3.py','ug_i2q');TS=load('CURRENT_RUN22954/LIUYAO/temporal_strength_e3.py','ts_i2q');PC=load('CURRENT_RUN23054/ORCHESTRATION/personal_reading_contract_e3.py','pc_i2q')
def run(payload=None):
 p=payload or {'question':'Có nên ký hợp đồng này?','category':'DOCUMENT'}
 lane=IR.route('QUESTION');v=IC.validate(lane['lane'],p)
 if v['state']!='READY':return {'state':'BLOCKED_INPUT','validation':v}
 rr=PR.route('QUESTION',has_question=True)
 me=ME.relation(4,7);ug=UG.route(p.get('category','DOCUMENT'));ts=TS.evaluate('卯','卯','酉')
 env=PC.envelope(rr['lane'],[{'method':'MEIHUA','state':'PROFILE_SPECIFIC','result':me},{'method':'LIUYAO','state':'PROFILE_SPECIFIC','useful_god':ug,'temporal':ts}])
 return {'state':'SCENARIO_COMPLETE','scenario':'QUESTION_DIVINATION','lane':lane['lane'],'methods':rr['methods'],'reading':env,'majority_vote':False,'guaranteed_outcome':False}
