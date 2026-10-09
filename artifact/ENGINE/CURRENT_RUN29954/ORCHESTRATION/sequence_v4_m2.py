from pathlib import Path
import importlib.util,sys
def _load(name,p):s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
BASE=Path(__file__).parents[1];CAL=_load('cal_m2',BASE/'SEQUENCE'/'set_calibration_m2.py');MET=_load('met_m2',BASE/'SEQUENCE'/'set_metrics_m2.py');NUL=_load('nul_m2',BASE/'SEQUENCE'/'budget_null_m2.py')
def evaluate_set_model(weights,universe,k,actual,candidates):
 probs=CAL.rescale_to_expected_k(weights,k);brier=CAL.event_membership_brier(probs,actual,universe)
 rows=[MET.set_metrics(c,actual) for c in candidates];best=max((r['hits'] for r in rows),default=0)
 null=NUL.null_best_distribution(universe,k,actual,n_candidates=max(1,len(candidates)),repeats=100,seed=17)
 gate=NUL.budget_matched_gate(best,null)
 return {'state':'EVALUATED','membership_brier':brier,'candidate_metrics':rows,'diversity':MET.diversity(candidates),'budget_gate':gate,'ranking_is_probability':False,'predictive_claim':False}
