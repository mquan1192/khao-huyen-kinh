import pathlib,sys
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import production_qualifier_v1 as q
def call(**kw):
 b=dict(integrity='PASS',capabilities=['READY'],partial_disclosed=True,conflicts_profiled=True,provenance_ready=True,empirical_claim=False,empirical_validated=False);b.update(kw);return q.qualify(**b)
def test_dims(): assert len(q.D['qualification_dimensions'])==6
def test_ready(): assert call()['status'].startswith('QUALIFIED')
def test_integrity(): assert 'INTEGRITY' in call(integrity='FAIL')['reasons']
def test_block(): assert 'BLOCKED_CAPABILITY' in call(capabilities=['BLOCKED_X'])['reasons']
def test_unknown(): assert 'BLOCKED_CAPABILITY' in call(capabilities=['UNKNOWN_X'])['reasons']
def test_partial(): assert 'PARTIAL_UNDISCLOSED' in call(capabilities=['PARTIAL_X'],partial_disclosed=False)['reasons']
def test_partial_ok(): assert call(capabilities=['PARTIAL_X'],partial_disclosed=True)['status'].startswith('QUALIFIED')
def test_profile(): assert 'PROFILE_ISOLATION' in call(conflicts_profiled=False)['reasons']
def test_prov(): assert 'PROVENANCE' in call(provenance_ready=False)['reasons']
def test_emp(): assert 'EMPIRICAL_EVIDENCE' in call(empirical_claim=True,empirical_validated=False)['reasons']
def test_emp_ok(): assert call(empirical_claim=True,empirical_validated=True)['status'].startswith('QUALIFIED')
def test_timeout(): assert q.D['policy']['runner_timeout_is_pass'] is False
