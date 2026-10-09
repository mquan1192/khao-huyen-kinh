import sys,pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'TAIYI'));import taiyi_stage_extraction_v2 as m

def test_eight(): assert len(m.STAGES)==8
def test_stage1(): assert m.stage(1)['name'].startswith('TAISUI')
def test_stage7(): assert 'ZHISUAN' in m.stage(7)['name']
def test_stage8(): assert 'PLACEMENT' in m.stage(8)['name']
def test_bad(): assert m.stage(9) is None
def test_10(): assert m.stage8_exact_example(10)['placed']==1
def test_24(): assert m.stage8_exact_example(24)['placed']==4
def test_16_guard(): assert m.stage8_exact_example(16)['placed'] is None
def test_direct_status(): assert m.stage(6)['source_status']=='DIRECT_EIGHT_STAGE_TEXT'
def test_not_full(): assert m.full_arithmetic_ready() is False
def test_number_order(): assert [x[0] for x in m.STAGES]==list(range(1,9))
def test_unique_names(): assert len({x[1] for x in m.STAGES})==8
