import pathlib,sys,yaml
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import c17_closure as c
def test_status(): assert c.D['status'].startswith('C17_CLOSED')
def test_total(): assert c.D['xjbf']['registry_total']==129
def test_mat(): assert c.D['xjbf']['materialized_candidate']==105
def test_un(): assert c.D['xjbf']['unmaterialized_preserved']==24
def test_sum(): assert c.D['xjbf']['materialized_candidate']+c.D['xjbf']['unmaterialized_preserved']==129
def test_partial(): assert c.D['xjbf']['coverage_status']=='PARTIAL_NOT_FULL'
def test_split(): assert c.D['xjbf']['sanhe_month12']=='PROFILE_SPLIT'
def test_feng(): assert c.D['fengshui']['generic_engine']=='BLOCKED'
def test_emp(): assert c.D['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_guardian(): assert c.D['guardian']=='CHECKPOINT_DUE'
def test_block(): assert c.ready_for_c18()['status'].startswith('BLOCKED')
def test_ready(): assert c.ready_for_c18(True)['status']=='READY_C18'
