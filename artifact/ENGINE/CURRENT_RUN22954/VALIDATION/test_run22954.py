import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'LIUYAO'/'temporal_strength_e3.py';s=importlib.util.spec_from_file_location('t',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_month_build(): assert '臨月建' in m.evaluate('寅','寅','子')['signals']
def test_month_break(): assert '月破' in m.evaluate('申','寅','子')['signals']
def test_day_same(): assert '臨日辰' in m.evaluate('子','寅','子')['signals']
def test_day_clash(): assert '日沖' in m.evaluate('午','寅','子')['signals']
def test_no_auto_verdict(): assert m.evaluate('卯','寅','子')['auto_verdict'] is False
