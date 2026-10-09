from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN40154/QUALIFICATION/grand_qualification_ix.py';s=importlib.util.spec_from_file_location('x3a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def q(): return M.qualify(ROOT)
def test_01_pass(): assert q()['pass']
def test_02_24_checks(): assert q()['check_count']==24
def test_03_no_failed(): assert q()['failed']==[]
def test_04_cold_boot(): assert q()['checks']['cold_boot']
def test_05_attacks(): assert q()['checks']['x1_attacks_contained']
def test_06_x2_engineering(): assert q()['checks']['x2_release_engineering']
def test_07_replay(): assert q()['checks']['deterministic_replay']
def test_08_six_debts(): assert q()['checks']['six_debts_unresolved']
def test_09_empirical(): assert q()['checks']['empirical_honesty']
def test_10_rc_decision_only(): assert q()['release_gate']=='QUALIFIED_FOR_RC_DECISION' and q()['release_action']=='NONE'
