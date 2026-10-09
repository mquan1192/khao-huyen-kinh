import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'CALENDAR/future_term_context_d3.py';s=importlib.util.spec_from_file_location('t',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def t():return m.term_anchors(2027,'Asia/Ho_Chi_Minh')
def test_seven_terms():assert len(t()['terms'])==7
def test_profile_modern():assert t()['profile'].startswith('MODERN_FIXED_QI')
def test_no_historical_assertion():assert t()['historical_jurisdiction_asserted'] is False
def test_liqiu_month():assert t()['terms']['立秋']['date'].startswith('2027-08')
def test_term_has_ganzhi():assert len(t()['terms']['夏至']['day_ganzhi'])==2
