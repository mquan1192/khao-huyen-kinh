import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'F1_CLOSURE.yaml';d=yaml.safe_load(P.read_text())
def test_bat_exec(): assert d['families']['BAT_TRACH_DA_YOU_NIAN']=='PROFILE_SPECIFIC_EXECUTABLE'
def test_form_partial(): assert 'PARTIAL' in d['families']['LUAN_TOU_FORM']
def test_sanhe_block(): assert d['families']['SAN_HE'].startswith('BLOCKED')
def test_xk_block(): assert d['families']['SAN_YUAN_XUAN_KONG'].startswith('BLOCKED')
def test_no_generic(): assert d['hard_rule']=='NO_GENERIC_FENGSHUI_ENGINE'
