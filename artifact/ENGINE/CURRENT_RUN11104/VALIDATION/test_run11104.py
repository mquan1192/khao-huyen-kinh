import sys, pathlib
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'DLR'))
import ke64_inventory_v2 as m

def test_v7(): assert m.volume_record(7)['section']=='課經集一'
def test_v8(): assert m.volume_record(8)['section']=='課經集二'
def test_v9(): assert m.volume_record(9)['section']=='課經集三'
def test_v10(): assert m.volume_record(10)['section']=='課經集四'
def test_bad_volume(): assert m.volume_record(6) is None
def test_witness(): assert m.volume_record(7)['digital_witness'].endswith('VERIFIED')
def test_known_yuanshou(): assert m.operator_status('元首課').startswith('RULE_BODY')
def test_known_shehai(): assert m.operator_status('涉害課').startswith('RULE_BODY')
def test_known_guanjue(): assert m.operator_status('官爵課').startswith('RULE_BODY')
def test_unknown_partial(): assert m.operator_status('未抽取課').startswith('SOURCE_PRESENT')
def test_not_full(): assert m.full_64_operator_ready() is False
def test_four_volumes(): assert set(m.SOURCE_VOLUMES)=={7,8,9,10}
