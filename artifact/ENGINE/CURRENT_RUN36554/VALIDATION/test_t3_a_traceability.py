from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t3a',R/'CURRENT_RUN36554/QUALIFICATION/operator_materialization_qualifier_t3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load()
def test_01_trace_pass(): assert M.traceability_audit()['state']=='TRACEABILITY_PASS'
def test_02_three_routes(): assert M.traceability_audit()['route_count']==3
def test_03_no_missing_files(): assert M.traceability_audit()['missing']==[]
def test_04_no_bad_advisory(): assert M.traceability_audit()['bad']==[]
def test_05_sanhe_qualified(): assert M.qualify_request({'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'})['state']=='QUALIFIED_BOUNDED_OPERATOR'
def test_06_xk_semantic_qualified(): assert M.qualify_request({'domain':'xuan_kong','operation':'period_semantic','period':1})['state']=='QUALIFIED_BOUNDED_OPERATOR'
def test_07_hour_subset_qualified(): assert M.qualify_request({'domain':'trach_nhat_hour','operation':'source_day','day_ganzhi':'甲子'})['state']=='QUALIFIED_BOUNDED_OPERATOR'
def test_08_calendar_fail_closed(): assert M.qualify_request({'domain':'historical_calendar','operation':'convert'})['state']=='QUALIFIED_FAIL_CLOSED'
def test_09_batch_qualified(): assert M.qualify_batch([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}])['state']=='LR_T_OPERATOR_BATCH_QUALIFIED'
def test_10_no_physical_dispatch(): assert M.qualify_batch([{'domain':'san_he','operation':'classify','stem':'甲','branch':'卯'}])['physical_action_dispatch'] is False
