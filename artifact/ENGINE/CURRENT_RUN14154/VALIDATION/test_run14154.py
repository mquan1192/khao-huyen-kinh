from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'CALENDAR/historical_table_gate_c25.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C25_HISTORICAL_CALENDAR_RECOVERY_V2.yaml').read_text(encoding='utf-8'))
def test_ready_zero(): assert d()['full_year_ready']==0
def test_blocked(): assert d()['state']=='BLOCKED_BY_TABLE'
def test_r2200_boundary(): assert d()['witnesses']['R2200']['print_window']=='1849_OR_1850'
def test_metadata_not_rows(): assert m.route_or_block(d()['witnesses']['VHV2814_1918'])=='BLOCKED_BY_TABLE'
def test_no_invented_rows(): assert sum(x['machine_rows'] for x in d()['witnesses'].values())==0
