import pathlib,sys
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import dependency_graph_v1 as g
def test_nodes(): assert len(g.D['nodes'])==11
def test_calendar_block(): assert g.node_state('CALENDAR_HISTORICAL_VN').startswith('BLOCKED')
def test_xjbf_partial(): assert '105' in g.node_state('XJBF')
def test_emp_block(): assert g.node_state('EMPIRICAL_LANE')=='BLOCKED_NO_REAL_DATASET'
def test_qz_modern(): assert g.node_state('QIZHENG_MODERN_EPHEMERIS').startswith('EXECUTABLE')
def test_qz_trad(): assert g.node_state('QIZHENG_TRADITIONAL_MAPPING').startswith('BLOCKED')
def test_down(): assert 'ZIWEI' in g.downstream('CALENDAR_MODERN')
def test_astronomy_edge(): assert any(e['type']=='ASTRONOMY_INPUT_NOT_IDENTITY' for e in g.D['edges'])
def test_no_vote(): assert g.naive_additive_vote_allowed() is False
def test_group(): assert 'ZIWEI' in g.D['dependency_groups']['SYMBOLIC_TRADITIONAL']
def test_reps(): assert len(g.independent_feature_representatives(['ZIWEI','DLR','XJBF']))==1
def test_classes(): assert g.D['nodes']['EMPIRICAL_LANE']['class']=='EMPIRICAL_CLAIM'
