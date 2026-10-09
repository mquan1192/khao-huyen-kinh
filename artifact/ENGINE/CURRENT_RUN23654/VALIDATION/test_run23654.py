import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'F2_CLOSURE.yaml';d=yaml.safe_load(P.read_text())
def test_spatial(): assert d['spatial_input']=='EXECUTABLE'
def test_axis(): assert d['orientation_axis_check']=='EXECUTABLE'
def test_bat(): assert d['bat_trach_zone_diagnosis'].startswith('PROFILE_SPECIFIC')
def test_minggua_not_claimed(): assert 'NO_MINGGUA' in d['resident_profile']
def test_missing_fail_closed(): assert d['missing_geometry']=='FAIL_CLOSED'
