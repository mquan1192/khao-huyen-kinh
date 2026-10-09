from pathlib import Path
import importlib.util,tempfile
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41954/PORTABILITY/portability_qualifier_z3.py';s=importlib.util.spec_from_file_location('z3a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_ready(): assert M.qualify()['state']=='PORTABILITY_READY'
def test_02_no_issues(): assert M.qualify()['issues']==[]
def test_03_files_positive(): assert M.qualify()['file_count']>100
def test_04_fingerprint_len(): assert len(M.qualify()['fingerprint'])==64
def test_05_deterministic(): assert M.qualify()['fingerprint']==M.qualify()['fingerprint']
def test_06_relative_ok(): assert M.portable_relpath('A/B.txt')
def test_07_abs_block(): assert not M.portable_relpath('/tmp/x')
def test_08_parent_block(): assert not M.portable_relpath('../x')
def test_09_release_none(): assert M.qualify()['release_action']=='NONE'
def test_10_canonical_false(): assert M.qualify()['canonical_promotion'] is False
