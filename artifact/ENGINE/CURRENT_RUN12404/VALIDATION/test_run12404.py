from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12404/REGISTRIES/HISTORICAL_CALENDAR_C19_SOURCE_RECOVERY_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_full_year_not_ready(): assert d()['full_year_ready']==0
def test_conversion_blocked(): assert d()['historical_conversion']=='BLOCKED_ON_TABLE_EXTRACTION'
def test_r2200_boundary_open(): assert d()['witnesses']['R2200']['transition_1850_inclusive_side']=='UNRESOLVED_PAGE_LEVEL'
def test_zero_rows_all(): assert all(v['annual_rows_machine_transcribed']==0 for v in d()['witnesses'].values())
