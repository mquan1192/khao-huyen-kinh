from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN42554/REHEARSAL/rc_package_rehearsal_aa2.py';s=importlib.util.spec_from_file_location('aa2b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
BASE={'release_action':'NONE','canonical_promotion':False,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
def q(**kw):x=dict(BASE);x.update(kw);return M.package_plan(x)
def test_01_release_violation(): assert q(release_action='RELEASE')['state']=='REHEARSAL_BLOCKED'
def test_02_canonical_violation(): assert q(canonical_promotion=True)['state']=='REHEARSAL_BLOCKED'
def test_03_empirical_violation(): assert q(empirical_state='VALIDATED')['state']=='REHEARSAL_BLOCKED'
def test_04_non_rehearsal_label(): assert M.package_plan(BASE,'V0.26.0-RC1')['state']=='REHEARSAL_BLOCKED'
def test_05_rehearsal_label(): assert M.package_plan(BASE,'V0.26.0-RC1-REHEARSAL')['state']=='REHEARSAL_READY'
def test_06_required_root_count(): assert len(M.REQUIRED_PACKAGE_ROOTS)==4
def test_07_sorted_files(): assert tuple(sorted(M.package_plan(BASE)['package_files']))==M.package_plan(BASE)['package_files']
def test_08_debt_calendar(): assert 'CALENDAR_TABLE_BYTES' in M.EXCLUDED_DEBTS
def test_09_debt_dataset(): assert 'REAL_IMMUTABLE_SEQUENCE_DATASET' in M.EXCLUDED_DEBTS
def test_10_mode_not_release(): assert M.package_plan(BASE)['label'].endswith('REHEARSAL')
