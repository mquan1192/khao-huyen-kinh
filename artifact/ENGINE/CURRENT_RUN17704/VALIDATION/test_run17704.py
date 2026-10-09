from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/release_inventory.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_all_records_explicit(): assert all(m.public_record_valid(x) for x in m.inventory().values())
def test_calendar_disabled(): assert m.release_enabled('historical_vietnam_calendar') is False
def test_ziwei_enabled_bounded(): assert m.inventory()['ziwei']['state']=='PARTIAL_PROFILE_SPECIFIC' and m.release_enabled('ziwei')
def test_unknown_disabled(): assert m.release_enabled('unknown') is False
def test_no_predictive_claim(): assert m.predictive_claim_allowed() is False
