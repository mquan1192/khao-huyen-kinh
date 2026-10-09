from pathlib import Path
import yaml
P=Path(__file__).resolve().parents[1]/'REGISTRIES/FINAL_CAPABILITY_MATRIX_RUN14054.yaml'
def d():return yaml.safe_load(P.read_text(encoding='utf-8'))
def test_horizon_closed_candidate(): assert d()['status']=='C24_GRAND_QUALIFICATION_II_CLOSED_CANDIDATE'
def test_empirical_not_promoted(): assert d()['capabilities']['EMPIRICAL_LANE']['state']=='EMPIRICALLY_UNVALIDATED' and d()['canonical_promotion'] is False
def test_historical_calendar_still_blocked(): assert d()['capabilities']['CALENDAR_HISTORICAL_VN']['state']=='BLOCKED_BY_TABLE'
def test_next_pointer_replan(): assert d()['next_run']==14055 and d()['continuation']=='REPLAN_REQUIRED_AFTER_APPROVED_HORIZON'
def test_no_next_horizon_auto_open(): assert d()['next_horizon']=='NOT_OPENED'
