import pathlib,sys
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import conflict_isolation_v1 as g
def test_count(): assert len(g.D['items'])==12
def test_split(): assert g.IDX['XJBF_SANHE_MONTH12']['state']=='PROFILE_SPLIT'
def test_block(): assert g.resolve_gate('XJBF_SANHE_MONTH12',{})['status']=='BLOCKED_PROFILE_REQUIRED'
def test_ready(): assert g.resolve_gate('XJBF_SANHE_MONTH12',{'sanhe_month12_profile':'TRANSMITTED_TABLE'})['status']=='NAMED_PROFILE_SELECTED'
def test_not_canon(): assert g.resolve_gate('XJBF_SANHE_MONTH12',{'sanhe_month12_profile':'x'})['canonicalized'] is False
def test_unknown(): assert g.resolve_gate('x',{})['status']=='BLOCKED_UNKNOWN_CONFLICT'
def test_no_majority(): assert g.majority_normalization_allowed() is False
def test_qz(): assert g.IDX['QIZHENG_TRADITIONAL_FRAME']['state']=='BLOCKED'
def test_cal(): assert g.IDX['VN_CAL_R2200_1850']['state']=='BOUNDARY_UNRESOLVED'
def test_ziwei(): assert g.IDX['ZIWEI_IZTRO_FENGGAO']['state']=='DOC_CODE_DRIFT'
def test_feng(): assert g.IDX['FENGSHUI_FAMILY']['required_profile']=='family_witness_operator'
def test_policy(): assert 'NO_MAJORITY' in g.D['policy']
