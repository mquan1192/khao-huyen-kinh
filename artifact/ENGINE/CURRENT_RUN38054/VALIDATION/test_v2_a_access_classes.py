from pathlib import Path
import importlib.util
P=Path(__file__).resolve().parents[1]/'SOURCE_EVIDENCE/primary_access_v2.py'
s=importlib.util.spec_from_file_location('v2a',P); M=importlib.util.module_from_spec(s); s.loader.exec_module(M)
def test_01_direct_without_bytes_blocked(): assert not M.classify('DIRECT_REPOSITORY_BYTES',False)['debt_closure_eligible']
def test_02_direct_with_bytes_eligible(): assert M.classify('DIRECT_REPOSITORY_BYTES',True)['debt_closure_eligible']
def test_03_catalog_not_direct(): assert not M.classify('BIBLIOGRAPHIC_HOLDING_RECORD',True)['direct_primary_bytes']
def test_04_derivative_not_direct(): assert not M.classify('DERIVATIVE_PUBLISHED_FACSIMILE',True)['direct_primary_bytes']
def test_05_community_not_direct(): assert not M.classify('COMMUNITY_ACCESS_REPORT',True)['direct_primary_bytes']
def test_06_other_period_not_substitute(): assert not M.classify('DIRECT_PAGE_IMAGE_OTHER_PERIOD',True)['debt_closure_eligible']
def test_07_retro_not_annual_bytes(): assert not M.classify('RETROSPECTIVE_CALENDRICAL_WITNESS',True)['debt_closure_eligible']
def test_08_multi_period_not_bytes(): assert M.classify('MULTI_PERIOD_WITNESS',False)['fail_closed']
def test_09_boundary_not_bytes(): assert M.classify('HISTORICAL_WITNESS_BOUNDARY',False)['fail_closed']
def test_10_unknown_fail_closed(): assert M.classify('UNKNOWN',True)['fail_closed']
