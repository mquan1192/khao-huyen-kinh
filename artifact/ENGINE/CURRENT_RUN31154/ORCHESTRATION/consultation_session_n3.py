from pathlib import Path
import importlib.util,sys
def _load(name,p):s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
ROOT=Path(__file__).parents[2]
R=_load('n1router',ROOT/'CURRENT_RUN30554'/'ORCHESTRATION'/'multi_goal_router_n1.py')
D=_load('n1dag',ROOT/'CURRENT_RUN30554'/'ORCHESTRATION'/'consultation_dag_n1.py')
P=_load('n2plan',ROOT/'CURRENT_RUN30854'/'ORCHESTRATION'/'countermeasure_planner_n2.py')
C=_load('n2conf',ROOT/'CURRENT_RUN30854'/'ORCHESTRATION'/'cross_domain_conflict_n2.py')
SENSITIVE={'birth_datetime','birth_place','address','exact_address','floorplan_raw','rows'}

def redact_payload(payload):
 return {k:('[REDACTED]' if k in SENSITIVE else v) for k,v in payload.items()}

def build(goals,payload,findings=None,actions=None,mode='CONCISE'):
 route=R.route(goals,payload)
 if route['state']!='READY':return {'state':route['state'],'missing_by_lane':route.get('missing_by_lane',{}),'lanes':route.get('lanes',[])}
 dag=D.build(route['lanes']);conf=C.preserve(findings or []);ap=P.plan(actions or [])
 trace={'lanes':route['lanes'],'dag':dag,'conflicts':conf,'action_gate':ap,'payload':redact_payload(payload)}
 return {'state':'CONSULTATION_READY','lanes':route['lanes'],'actions':[x['action'] for x in ap['accepted']],'blocked_actions':ap['blocked'],'conflict_state':conf['state'],'majority_vote':False,'guaranteed_outcomes':False,'trace':trace if mode=='AUDIT' else None,'mode':mode}
