import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'sexagenary_hour_table_contract_j1.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_cycle_len(): assert len(m.sexagenary_cycle())==60
def test_cycle_start(): assert m.sexagenary_cycle()[:3]==['甲子','乙丑','丙寅']
def test_cycle_contains_renzi(): assert '壬子' in m.sexagenary_cycle()
def test_cycle_contains_jihai(): assert '己亥' in m.sexagenary_cycle()
def test_bad_heading_not_cycle(): assert '巳亥' not in m.sexagenary_cycle()
