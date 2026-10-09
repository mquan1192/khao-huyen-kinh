from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/cross_witness_boundary_c32.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C32_CROSS_WITNESS_BOUNDARY_V1.yaml').read_text())
def test_print_window_not_forced(): assert m.r2200_print_window({'earliest_print_year':1849,'latest_print_year':1850})=={'state':'UNCERTAINTY_INTERVAL','years':(1849,1850)}
def test_historical_authority_rank(): assert m.authority_value('historical_used')>m.authority_value('precomputed_future')
def test_table_identity_requires_hash(): assert not m.same_calendar_claim({}, {})
def test_equal_hash_supports_identity_at_data_level(): assert m.same_calendar_claim({'table_hash':'a'},{'table_hash':'a'})
def test_no_description_to_table_inference(): assert not m.infer_table_from_description() and d()['table_hashes_available'] is False
