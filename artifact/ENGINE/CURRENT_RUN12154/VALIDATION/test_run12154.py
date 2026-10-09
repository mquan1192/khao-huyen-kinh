import pathlib,sys
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import empirical_claim_gate_v1 as g
def full(): return dict(data_class='REAL',immutable_freeze_hash='abc',chronology_ok=True,leakage_free=True,baseline_scored=True,null_tests_scored=True,holdout_scored=True,dependency_audited=True,registered_before_event=True,real_outcomes_scored=True)
def test_state(): assert g.D['current_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_no_data(): assert g.evaluate({})['status']=='BLOCKED_NO_REAL_FROZEN_DATASET'
def test_synth(): assert g.evaluate({'data_class':'SYNTHETIC','immutable_freeze_hash':'x'})['predictive_claim_allowed'] is False
def test_full(): assert g.evaluate(full())['predictive_claim_allowed'] is True
def test_chrono():
 e=full();e['chronology_ok']=False;assert 'CHRONOLOGY_AND_LEAKAGE_AUDIT' in g.evaluate(e)['missing']
def test_null():
 e=full();e['null_tests_scored']=False;assert 'BASELINE_AND_NULL_TESTS' in g.evaluate(e)['missing']
def test_holdout():
 e=full();e['holdout_scored']=False;assert 'UNTOUCHED_HOLDOUT_OR_WALK_FORWARD' in g.evaluate(e)['missing']
def test_dependency():
 e=full();e['dependency_audited']=False;assert 'DEPENDENCY_AUDIT' in g.evaluate(e)['missing']
def test_prospective():
 e=full();e['registered_before_event']=False;assert 'PROSPECTIVE_PRE_EVENT_REGISTRATION' in g.evaluate(e)['missing']
def test_outcomes():
 e=full();e['real_outcomes_scored']=False;assert 'REAL_OUTCOME_EVALUATION' in g.evaluate(e)['missing']
def test_rank(): assert g.ranking_is_probability() is False
def test_chain(): assert len(g.D['required_chain'])==7
