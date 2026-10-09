from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40154/QUALIFICATION/grand_qualification_ix.py';s=importlib.util.spec_from_file_location('x3b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def c(): return M.qualify(ROOT)['checks']
def test_01_disjoint(): assert c()['supported_excluded_disjoint']
def test_02_trach_excluded(): assert c()['no_full_trach']
def test_03_calendar_excluded(): assert c()['no_calendar_conversion']
def test_04_jielan_excluded(): assert c()['no_jielan_direct']
def test_05_sanhe_excluded(): assert c()['no_san_he_full']
def test_06_xuankong_excluded(): assert c()['no_xuan_kong_full']
def test_07_sequence_excluded(): assert c()['no_sequence_empirical']
def test_08_no_release(): assert c()['no_release_action']
def test_09_no_canonical(): assert c()['no_canonical_promotion']
def test_10_next_horizon_not_approved(): assert c()['next_horizon_not_approved']
