import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/hour_selector_d3.py';s=importlib.util.spec_from_file_location('h',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_zi_wu_break():assert m.relation('子','午')[0]=='時破'
def test_zi_chou_liuhe():assert m.relation('子','丑')[0]=='六合'
def test_zi_shen_trine():assert m.relation('子','申')[0]=='三合'
def test_no_break_in_suggestions():assert all(x['relation']!='時破' for x in m.suggest_hours('子')['suggestions'])
def test_full_table_not_claimed():assert m.suggest_hours('子')['suggestions'][0]['full_hour_table_claim'] is False
