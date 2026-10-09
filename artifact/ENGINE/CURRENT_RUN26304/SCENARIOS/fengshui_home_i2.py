from __future__ import annotations
from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
def load(rel,name):
 p=ROOT/rel;s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
IR=load('CURRENT_RUN24904/ORCHESTRATION/intent_router_h1.py','ir_i2f');IC=load('CURRENT_RUN24954/ORCHESTRATION/input_contract_h1.py','ic_i2f');DG=load('CURRENT_RUN23504/FENGSHUI/spatial_diagnosis_f2.py','dg_i2f');CM=load('CURRENT_RUN23704/FENGSHUI/countermeasure_f3.py','cm_i2f');PR=load('CURRENT_RUN23854/FENGSHUI/prioritize_f3.py','prio_i2f');AD=load('CURRENT_RUN23954/ORCHESTRATION/fengshui_advisor_f3.py','ad_i2f')
def run(payload=None):
 p=payload or {'sitting_bearing':315.0,'facing_bearing':135.0,'zones':[{'zone_type':'MAIN_DOOR','bearing':225.0},{'zone_type':'BED','bearing':270.0},{'zone_type':'KITCHEN','bearing':45.0}]}
 lane=IR.route('FENG_SHUI');v=IC.validate(lane['lane'],p)
 if v['state']!='READY':return {'state':'BLOCKED_INPUT','validation':v}
 if not p.get('zones'):return {'state':'BLOCKED_GEOMETRY','reason':'zones required'}
 d=DG.diagnose(p['sitting_bearing'],p['zones']);c=CM.candidates(d);ranked=PR.rank(c['candidates'],{'max_disruption':5});a=AD.build(d,ranked)
 return {'state':'SCENARIO_COMPLETE','scenario':'FENGSHUI_HOME','lane':lane['lane'],'advisory':a,'traditional_only':True,'guaranteed_outcome':False}
