from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN42554/REHEARSAL/rc_package_rehearsal_aa2.py';s=importlib.util.spec_from_file_location('aa2a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def st():return {'release_action':'NONE','canonical_promotion':False,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
def test_01_ready(): assert M.package_plan(st())['state']=='REHEARSAL_READY'
def test_02_no_release_artifact(): assert M.package_plan(st())['release_artifact_created'] is False
def test_03_release_none(): assert M.package_plan(st())['release_action']=='NONE'
def test_04_canonical_false(): assert M.package_plan(st())['canonical_promotion'] is False
def test_05_empirical_false(): assert M.package_plan(st())['empirical_promotion'] is False
def test_06_authority_required(): assert M.package_plan(st())['requires_explicit_release_authority'] is True
def test_07_six_exclusions(): assert len(M.package_plan(st())['excluded_debts'])==6
def test_08_fingerprint(): assert len(M.package_plan(st())['fingerprint'])==64
def test_09_deterministic(): assert M.package_plan(st())['fingerprint']==M.package_plan(st())['fingerprint']
def test_10_execute_blocked():
 try:M.execute_release()
 except PermissionError:return
 assert False
