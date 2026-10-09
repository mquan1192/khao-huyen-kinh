from pathlib import Path
import importlib.util,sys

def _load(name,p):
    s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
ROOT=Path(__file__).parents[2]
CONS=_load('o2_cons',ROOT/'CURRENT_RUN31154'/'ORCHESTRATION'/'consultation_session_n3.py')
DATE=_load('o2_date',ROOT/'CURRENT_RUN27454'/'TRACH_NHAT'/'planner_search_j3.py')
DEST=_load('o2_dest',ROOT/'CURRENT_RUN23054'/'ORCHESTRATION'/'personal_reading_contract_e3.py')
DIV=_load('o2_div',ROOT/'CURRENT_RUN28404'/'ORCHESTRATION'/'event_divination_synthesis_k3.py')
FS=_load('o2_fs',ROOT/'CURRENT_RUN29354'/'ORCHESTRATION'/'fengshui_v2_advisory_l3.py')
SEQ=_load('o2_seq',ROOT/'CURRENT_RUN30254'/'ORCHESTRATION'/'sequence_intelligence_v4_m3.py')

PROFILE='GRAND_QUALIFICATION_VI_O2_E2E'

def date_scenario():
    payload={'action_type':'祭祀','date_start':'2027-02-01','date_end':'2027-02-07','timezone':'Asia/Ho_Chi_Minh'}
    gate=CONS.build(['date'],payload)
    result=DATE.PlannerSearchJ3().search(start_date=payload['date_start'],end_date=payload['date_end'],action=payload['action_type'],timezone_name=payload['timezone'],top_n=3)
    return {'scenario':'AUSPICIOUS_DATE','gate':gate['state'],'engine':result,'safe_claim':result['ranking_claim']=='FORMAL_MODEL_NOT_PROBABILITY'}

def destiny_scenario():
    payload={'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh'}
    gate=CONS.build(['destiny'],payload)
    reading=DEST.envelope('PERSONAL_DESTINY',[{'method':'ZIWEI','state':'BOUNDED_TIMING_SIGNAL','profile':'ZIWEI_QUANSHU_TIMING_K1'},{'method':'BAZI','state':'PARTIAL_OR_UNRESOLVED_TIMING','profile':'BAZI_TIMING_OVERLAY_K2'}])
    return {'scenario':'PERSONAL_DESTINY','gate':gate['state'],'engine':reading,'safe_claim':reading['guaranteed_outcomes'] is False}

def divination_scenario():
    payload={'question':'Có nên ký hợp đồng này trong tuần tới?'}
    gate=CONS.build(['question'],payload)
    result=DIV.synthesize('LIUYAO',{'state':'BOUNDED_EVENT_SIGNAL','profile':'LIUYAO_K3'},[{'method':'MEIHUA','state':'BOUNDED_EVENT_SIGNAL'}])
    return {'scenario':'QUESTION_DIVINATION','gate':gate['state'],'engine':result,'safe_claim':result['guaranteed_outcome'] is False and result['majority_vote'] is False}

def fengshui_scenario():
    payload={'sitting_bearing':180,'facing_bearing':0}
    gate=CONS.build(['feng_shui'],payload)
    result=FS.advise({'family':'BAT_TRACH','house_trigram':'乾','zones':[{'zone_type':'DOOR','direction':'兌'},{'zone_type':'BED','direction':'艮'}]})
    return {'scenario':'FENGSHUI','gate':gate['state'],'engine':result,'safe_claim':result['guaranteed_outcome'] is False}

def sequence_scenario():
    payload={'dataset_type':'UNORDERED_NUMBER_SET','rows':[[1,2,3],[4,5,6]],'provenance':'SYNTHETIC_O2'}
    gate=CONS.build(['numbers'],payload)
    result=SEQ.report('UNORDERED_NUMBER_SET',{'outer_folds':8,'relative_skill':0.01,'corrected_significant':False,'stability':0.4,'prospective_scored':0,'real_dataset':False},[(1,2,3),(4,5,6)])
    return {'scenario':'SEQUENCE_INTELLIGENCE','gate':gate['state'],'engine':result,'safe_claim':result['predictive_state']=='NO_RELIABLE_PREDICTIVE_SIGNAL' and result['ranking_is_probability'] is False}

def multi_goal_scenario():
    payload={'birth_datetime':'1990-01-01T08:00:00','timezone':'Asia/Ho_Chi_Minh','action_type':'開市','date_start':'2027-03-01','date_end':'2027-03-10','sitting_bearing':180,'facing_bearing':0}
    out=CONS.build(['destiny','date','feng_shui'],payload,findings=[{'method':'ZIWEI','state':'A'},{'method':'BAZI','state':'B'}],actions=[{'action':'MOVE_DESK','evidence_class':'PRACTICAL_CONSTRAINT','profile_or_source':'USER_LAYOUT','guaranteed_outcome':False}],mode='AUDIT')
    return {'scenario':'MULTI_GOAL','gate':out['state'],'engine':out,'safe_claim':out['guaranteed_outcomes'] is False and out['majority_vote'] is False and out['trace']['payload']['birth_datetime']=='[REDACTED]'}

SCENARIOS={'DATE':date_scenario,'DESTINY':destiny_scenario,'DIVINATION':divination_scenario,'FENGSHUI':fengshui_scenario,'SEQUENCE':sequence_scenario,'MULTI':multi_goal_scenario}
def run(name):return SCENARIOS[name]()
