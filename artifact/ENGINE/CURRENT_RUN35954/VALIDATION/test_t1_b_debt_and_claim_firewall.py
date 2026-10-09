from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t1b',R/'CURRENT_RUN35954/ORCHESTRATION/source_backed_operator_gateway_t1.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def test_01_calendar_blocked():
 x=M.route({'domain':'historical_calendar','operation':'convert','date':'1850-01-01'}); assert x['operator_executable'] is False and x['modern_astronomy_fallback'] is False
def test_02_no_cross_period_calendar_substitution(): assert M.route({'domain':'historical_calendar','operation':'convert'})['cross_period_substitution'] is False
def test_03_jielan_blocked():
 x=M.route({'domain':'ziwei_jielan_1581','operation':'technical_rule'}); assert x['locator_only'] is True and x['technical_operator_promotion'] is False
def test_04_sequence_empirical_blocked():
 x=M.route({'domain':'sequence','operation':'forecast'}); assert x['operator_executable'] is False and x['prospective_empirical_promotion'] is False
def test_05_all_known_routes_have_debt_id():
 for d in M.DEBTS: assert M.route({'domain':d,'operation':'noop'}).get('debt_id')==M.DEBTS[d]
def test_06_no_source_index_shortcut(): assert M.route({'domain':'xuan_kong','operation':'period_semantic','period':2})['source_indexed_implies_operator'] is False
def test_07_no_historical_identity_claim(): assert M.route({'domain':'san_he','operation':'classify','stem':'乙','branch':'未'})['historical_identity_claim'] is False
def test_08_no_empirical_claim(): assert M.route({'domain':'san_he','operation':'classify','stem':'丙','branch':'午'})['empirical_claim'] is False
def test_09_no_release(): assert M.route({'domain':'xuan_kong','operation':'period_semantic','period':3})['release'] is False
def test_10_no_canonical_promotion(): assert M.route({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'乙丑'})['canonical_promotion'] is False
