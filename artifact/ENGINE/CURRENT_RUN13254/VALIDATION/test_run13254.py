from pathlib import Path
from datetime import datetime,timedelta,timezone
import importlib.util
R=Path(__file__).resolve().parents[2];spec=importlib.util.spec_from_file_location('m',R/'CURRENT_RUN13254/QIMEN/qimen_auto_router_c22.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
T=datetime(2026,12,21,tzinfo=timezone.utc)
def test_zhengshou(): assert m.route(solar_term_name='冬至',solar_term_time=T,futou_time=T,futou_branch='子')['relation']=='正授'
def test_chao(): assert m.route(solar_term_name='冬至',solar_term_time=T,futou_time=T-timedelta(days=1),futou_branch='辰')['relation']=='超'
def test_jie(): assert m.route(solar_term_name='夏至',solar_term_time=T,futou_time=T+timedelta(days=1),futou_branch='寅')['relation']=='接'
def test_profile_isolation(): assert m.route(solar_term_name='冬至',solar_term_time=T,futou_time=T,futou_branch='子',profile='OTHER')['status']=='BLOCKED_UNKNOWN_PROFILE'
def test_datetime_required(): assert m.route(solar_term_name='冬至',solar_term_time=1,futou_time=2,futou_branch='子')['status'].startswith('BLOCKED')
