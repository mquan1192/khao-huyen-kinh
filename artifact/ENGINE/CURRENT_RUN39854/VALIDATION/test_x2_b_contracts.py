from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN39854/QUALIFICATION/release_engineering_x2.py';s=importlib.util.spec_from_file_location('x2b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)

def test_01_schema_complete(): assert M.schema_contract(ROOT)['missing']==[]
def test_02_pointer_match(): assert M.schema_contract(ROOT)['pointer_match']
def test_03_active_line_match(): assert M.schema_contract(ROOT)['active_line_match']
def test_04_release_none(): assert M.schema_contract(ROOT)['release_action']=='NONE'
def test_05_empirical_honesty(): assert M.schema_contract(ROOT)['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_06_freeze_run(): assert M.historical_freeze(ROOT)['run']==39554
def test_07_freeze_next_unopened(): assert M.historical_freeze(ROOT)['next_at_freeze']=='UNOPENED'
def test_08_interrupted_blocks_next(): assert not M.checkpoint_transition('HANDOFF_REQUIRED',True)['allowed']
def test_09_safe_allows_next(): assert M.checkpoint_transition('SAFE',True)['allowed']
def test_10_v0_backward_family(): assert M.backward_compatibility('V0.24.x-DEV','V0.25.x-DEV')['same_dev_family']
