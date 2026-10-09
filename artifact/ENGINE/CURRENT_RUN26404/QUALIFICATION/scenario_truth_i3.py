from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
SCENARIOS={26104:'wedding_date_i2.py',26154:'construction_date_i2.py',26204:'personal_destiny_i2.py',26254:'question_divination_i2.py',26304:'fengshui_home_i2.py',26354:'sequence_prediction_i2.py'}
def _load(run,f):
 p=ROOT/f'CURRENT_RUN{run}'/'SCENARIOS'/f;s=importlib.util.spec_from_file_location(f'i3_{run}',p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
def audit():
 rows=[]
 for run,f in SCENARIOS.items():
  out=_load(run,f).run();rows.append({'run':run,'scenario':out['scenario'],'state':out['state'],'guaranteed':bool(out.get('guaranteed_outcome',False)),'probability_claim':bool(out.get('probability_claim',False))})
 return {'state':'PASS' if all(x['state']=='SCENARIO_COMPLETE' and not x['guaranteed'] and not x['probability_claim'] for x in rows) else 'FAIL','rows':rows,'scenario_count':len(rows),'majority_vote':False}
