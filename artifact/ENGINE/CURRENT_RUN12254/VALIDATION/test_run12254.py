import pathlib,sys
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import longrun_closure_run12254 as c
def test_status(): assert c.D['status'].startswith('LONG_RUN_RUN10455_12254_CLOSED')
def test_pointer(): assert c.D['next_pointer']==12255
def test_replan(): assert c.D['continuation_state']=='REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def test_cycles(): assert len(c.D['cycles'])==6
def test_xjbf(): assert c.D['capabilities']['XJBF']['state']=='PARTIAL_105_OF_129'
def test_calendar(): assert c.D['capabilities']['HISTORICAL_VN_CALENDAR']['state']=='BLOCKED_TABLE_EXTRACTION'
def test_emp(): assert c.D['capabilities']['EMPIRICAL']['state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_pred(): assert c.predictive_claim_allowed() is False
def test_pending(): assert c.terminal_state()['status']=='HANDOFF_REQUIRED'
def test_verified(): assert c.terminal_state(True)['status']=='HANDOFF_VERIFIED_NEW_CHAT_READY'
def test_hierarchy(): assert c.D['canonical_hierarchy_changed'] is False
def test_guardian(): assert c.D['guardian']=='CHECKPOINT_DUE'
