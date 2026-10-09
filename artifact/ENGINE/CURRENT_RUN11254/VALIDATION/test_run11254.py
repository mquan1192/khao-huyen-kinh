import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'DLR'));import special_path_router_v2 as m

def test_ke_first(): assert m.route(direct_ke=True)['path']=='DIRECT_KE'
def test_fuyin(): assert m.route(direct_ke=False,plate_state='FUYIN')['path']=='FUYIN'
def test_fanyin(): assert m.route(direct_ke=False,plate_state='FANYIN')['path']=='FANYIN'
def test_bazhuan(): assert m.route(direct_ke=False,bazhuan=True,no_ke=True)['path']=='BAZHUAN'
def test_bazhuan_requires_no_ke(): assert m.route(direct_ke=False,bazhuan=True,no_ke=False)['path'] is None
def test_bieze(): assert m.route(direct_ke=False,bieze=True,no_ke=True)['path']=='BIEZE'
def test_bieze_requires_no_ke(): assert m.route(direct_ke=False,bieze=True,no_ke=False)['path'] is None
def test_no_ke_fallthrough(): assert m.route(direct_ke=False,no_ke=True)['status'].startswith('FALLTHROUGH')
def test_missing_blocked(): assert m.route(direct_ke=False)['status'].startswith('BLOCKED')
def test_eligibility_yes(): assert m.may_use_bieze_without_eligibility(True)
def test_eligibility_no(): assert not m.may_use_bieze_without_eligibility(False)
def test_special_set(): assert 'MAOXING' in m.SPECIAL
