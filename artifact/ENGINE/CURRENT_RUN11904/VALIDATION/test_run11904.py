import pathlib,sys,yaml
D=pathlib.Path(__file__).parents[1];sys.path.insert(0,str(D/'ORCHESTRATION'));import c17_provenance_gate as g
def test_controls(): assert len(g.D['negative_controls'])==5
def test_xblock(): assert g.gate('XJBF',{})['status']=='BLOCKED_PROVENANCE'
def test_fblock(): assert g.gate('FENGSHUI',{})['status']=='BLOCKED_PROVENANCE'
def test_unknown(): assert g.gate('x',{})['status']=='BLOCKED_UNKNOWN_METHOD'
def test_xready(): assert g.gate('XJBF',{k:'x' for k in g.D['methods']['XJBF']['required']})['status']=='PROVENANCE_READY'
def test_fready(): assert g.gate('FENGSHUI',{k:'x' for k in g.D['methods']['FENGSHUI']['required']})['status']=='PROVENANCE_READY'
def test_claim(): assert 'REPRODUCIBILITY' in g.D['claim_ceiling']
def test_yiji(): assert 'DO_NOT_INFER_FORMULA_FROM_YIJI_ONLY' in g.D['negative_controls']
def test_sanhe(): assert 'DO_NOT_NORMALIZE_SANHE_MONTH12' in g.D['negative_controls']
def test_merge(): assert 'DO_NOT_MERGE_FENGSHUI_FAMILIES' in g.D['negative_controls']
def test_empirical(): assert any('EMPIRICAL' in x for x in g.D['negative_controls'])
def test_genealogy(): assert any('GENEALOGY' in x for x in g.D['negative_controls'])
