from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN42854/QUALIFICATION/grand_qualification_x.py';s=importlib.util.spec_from_file_location('aa3a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def q():return M.qualify(ROOT)
def test_01_pass(): assert q()['pass'] is True
def test_02_24_checks(): assert q()['check_count']==24
def test_03_no_failed(): assert q()['failed']==[]
def test_04_gate(): assert q()['release_gate']=='QUALIFIED_FOR_RC_DECISION_REFRESHED'
def test_05_rc_version(): assert q()['suggested_rc_version']=='V0.26.0-RC1'
def test_06_release_none(): assert q()['release_action']=='NONE'
def test_07_canonical_false(): assert q()['canonical_promotion'] is False
def test_08_empirical_honest(): assert q()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
def test_09_next_not_approved(): assert q()['next_horizon_approved'] is False
def test_10_all_bool(): assert all(isinstance(v,bool) for v in q()['checks'].values())
