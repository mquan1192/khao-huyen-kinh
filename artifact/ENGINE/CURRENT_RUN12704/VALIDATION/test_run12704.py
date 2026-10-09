from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'CALENDAR'))
from historical_authority_router_v3 import *
def test_no_table(): assert route(1800)['status']=='NO_EXECUTABLE_TABLE'
def test_parallel_needs_jurisdiction(): assert route(1800,available_profiles=('VN:A','QING:B'))['status']=='AMBIGUOUS_JURISDICTION'
def test_explicit_route(): assert route(1800,'VN',('VN:A','QING:B'))['profile']=='VN:A'
def test_no_fallbacks(): assert not allow_qing_fallback_for_vietnam() and not allow_modern_vn_fallback_for_historical()
