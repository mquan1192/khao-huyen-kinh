from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40454/OPERATIONS/authority_lens_y1.py';s=importlib.util.spec_from_file_location('y1a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def a(): return M.authority_state()
def test_01_line(): assert a()['active_line']=='V0.26.x-DEV'
def test_02_run(): assert a()['through_run']==40454
def test_03_next(): assert a()['next_run']==40455
def test_04_release_none(): assert a()['release_action']=='NONE'
def test_05_user_release_false(): assert a()['user_release_approved'] is False
def test_06_no_canonical(): assert a()['canonical_promotion'] is False
def test_07_rc_gate(): assert a()['release_gate']=='QUALIFIED_FOR_EXPLICIT_RC_DECISION'
def test_08_rc_not_release(): assert a()['effective_state']=='RC_DECISION_QUALIFIED_NOT_RELEASED'
def test_09_archive_only(): assert a()['historical_v1_authority']=='ARCHIVE_AUDIT_ONLY'
def test_10_empirical(): assert a()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
