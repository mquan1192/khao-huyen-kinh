from pathlib import Path
import importlib.util,tempfile
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN41954/PORTABILITY/portability_qualifier_z3.py';s=importlib.util.spec_from_file_location('z3b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_sorted():
 x=M.canonical_files();assert x==sorted(x)
def test_02_no_pycache(): assert not any('__pycache__' in x for x in M.canonical_files())
def test_03_no_pytest_cache(): assert not any('.pytest_cache' in x for x in M.canonical_files())
def test_04_no_current_checksum(): assert not any(x.startswith('META/CHECKSUMS_FULL_RUN') for x in M.canonical_files())
def test_05_required_readme(): assert '00_READ_ME_FIRST.md' in M.canonical_files()
def test_06_required_start(): assert 'START_HERE.md' in M.canonical_files()
def test_07_manifest_rows_hash():
 rows=M.content_manifest(files=['00_READ_ME_FIRST.md']);assert len(rows)==1 and len(rows[0][1])==64
def test_08_missing_raises():
 try:M.content_manifest(files=['NO_SUCH'])
 except FileNotFoundError:return
 assert False
def test_09_unsafe_raises():
 try:M.content_manifest(files=['../x'])
 except ValueError:return
 assert False
def test_10_manifest_deterministic(): assert M.content_manifest(files=['START_HERE.md'])==M.content_manifest(files=['START_HERE.md'])
