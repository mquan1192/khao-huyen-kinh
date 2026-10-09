from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40454/OPERATIONS/authority_lens_y1.py';s=importlib.util.spec_from_file_location('y1b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def c(): return M.public_capability_envelope()
def test_01_calendar_disabled(): assert c()['historical_vietnam_calendar']['enabled'] is False
def test_02_empirical_disabled(): assert c()['empirical']['enabled'] is False
def test_03_empirical_no_claim(): assert c()['empirical']['predictive_claim_allowed'] is False
def test_04_ziwei_enabled(): assert c()['ziwei']['enabled'] is True
def test_05_qimen_enabled(): assert c()['qimen']['enabled'] is True
def test_06_feng_enabled(): assert c()['feng_shui']['enabled'] is True
def test_07_unknown_blocked(): assert M.safe_route('does_not_exist')['status']=='UNKNOWN_MODULE_BLOCKED'
def test_08_profile_required(): assert M.safe_route('ziwei')['status']=='PROFILE_REQUIRED'
def test_09_dev_route(): assert M.safe_route('ziwei','P')['status']=='DEV_ROUTE_READY'
def test_10_not_released(): assert M.safe_route('ziwei','P')['released'] is False
