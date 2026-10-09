from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN42854/QUALIFICATION/grand_qualification_x.py';s=importlib.util.spec_from_file_location('aa3b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def c():return M.qualify(ROOT)['checks']
def test_01_gqix(): assert c()['gqix_history_still_passes']
def test_02_y3(): assert c()['operational_y3_passes']
def test_03_z3(): assert c()['portability_z3_ready']
def test_04_aa1_no_promotion(): assert c()['aa1_non_promotional']
def test_05_aa2_no_artifact(): assert c()['aa2_no_release_artifact']
def test_06_six_debts(): assert c()['six_debts_unresolved']
def test_07_freeze_42254(): assert c()['freeze_42254']
def test_08_freeze_42554(): assert c()['freeze_42554']
def test_09_freeze_42854(): assert c()['freeze_42854']
def test_10_terminal_unopened(): assert c()['run42855_unopened']
