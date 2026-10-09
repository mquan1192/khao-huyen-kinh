from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12554/REGISTRIES/C19_SOURCE_CLOSURE_MATRIX_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_cycle_closed(): assert d()['status']=='C19_CLOSED_CANDIDATE_WITH_PRECISE_BLOCKERS'
def test_calendar_still_table_blocked(): assert d()['capabilities']['HISTORICAL_VN_CALENDAR']['state']=='BLOCKED_BY_TABLE'
def test_qizheng_not_promoted(): assert d()['capabilities']['QIZHENG']['state']=='COMPUTATIONAL_ONLY'
def test_empirical_unvalidated(): assert d()['capabilities']['EMPIRICAL']['state']=='EMPIRICALLY_UNVALIDATED'
def test_fengshui_generic_false(): assert d()['policy']['generic_fengshui_engine'] is False
def test_next_pointer(): assert d()['next_run']==12555
