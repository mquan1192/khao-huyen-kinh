from __future__ import annotations
from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2]
def load(rel,name):
 p=ROOT/rel;s=importlib.util.spec_from_file_location(name,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
IR=load('CURRENT_RUN24904/ORCHESTRATION/intent_router_h1.py','ir_i2s');IC=load('CURRENT_RUN24954/ORCHESTRATION/input_contract_h1.py','ic_i2s');FR=load('CURRENT_RUN24004/SEQUENCE/dataset_freeze_g1.py','fr_i2s');UD=load('CURRENT_RUN24054/SEQUENCE/unordered_diagnostics_g1.py','ud_i2s');CG=load('CURRENT_RUN24504/SEQUENCE/candidate_generation_g2.py','cg_i2s');Q=load('CURRENT_RUN24804/SEQUENCE/qualification_g3.py','q_i2s');PA=load('CURRENT_RUN24754/SEQUENCE/prediction_artifact_g3.py','pa_i2s');SI=load('CURRENT_RUN24854/ORCHESTRATION/sequence_intelligence_v3.py','si_i2s')
def default_rows(n=240):
 # deterministic rotating sets: useful for plumbing tests, not evidence of real-world predictive skill
 return [sorted({((i*7+j*11)%49)+1 for j in range(6)}) for i in range(n)]
def run(payload=None):
 rows=(payload or {}).get('rows') or default_rows();p={'dataset_type':'UNORDERED_NUMBER_SET','rows':rows,'provenance':(payload or {}).get('provenance','SYNTHETIC_I2_FIXTURE')}
 lane=IR.route('NUMBERS');v=IC.validate(lane['lane'],p)
 if v['state']!='READY':return {'state':'BLOCKED_INPUT','validation':v}
 fr=FR.freeze(rows,p['dataset_type'],p['provenance']);freq=UD.frequencies(rows);weights={k:float(v)+1 for k,v in freq.items()};cands=CG.diversify(CG.generate(weights,6,8,seed=42),max_overlap=.7)
 qual=Q.qualify(folds=8,model_score=.50,baseline_score=.50,corrected_significant=False,stability=.5,prospective_runs=0)
 frozen=PA.freeze(fr['sha256'],len(rows)-1,cands[:3],['COOCCURRENCE_WEIGHTED_G2'],'I2_SYNTHETIC_VALIDATION') if cands else {'state':'BLOCKED_NO_CANDIDATES'}
 diagnostics={'membership_entropy':UD.membership_entropy(rows),'unique_values':len(freq),'synthetic_fixture':True}
 out=SI.result(p['dataset_type'],diagnostics,cands[:5],qual)
 return {'state':'SCENARIO_COMPLETE','scenario':'SEQUENCE_PREDICTION','lane':lane['lane'],'analysis':out,'frozen_prediction':frozen,'dataset_hash':fr['sha256'],'probability_claim':False}
