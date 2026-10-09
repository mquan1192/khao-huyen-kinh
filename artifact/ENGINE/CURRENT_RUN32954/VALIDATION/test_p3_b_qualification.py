import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'QUALIFICATION'))
import lr_p_grand_closure_p3 as P

def q(): return P.qualify()
def test_11_closed(): assert q()['state']=='LR_P_CLOSED_BOUNDED'
def test_12_no_full_hour(): assert q()['hour_full_table_executable'] is False
def test_13_no_hist_fallback(): assert q()['historical_calendar_fallback'] is False
def test_14_no_marriage_shortcut(): assert q()['marriage_age_shortcut'] is False
def test_15_no_sanhe_auto(): assert q()['san_he_auto_execute'] is False
def test_16_no_xk_auto(): assert q()['xuan_kong_auto_execute'] is False
def test_17_no_vote(): assert q()['majority_vote'] is False
def test_18_no_empirical_upgrade(): assert q()['empirical_validation'] is False
def test_19_no_release(): assert q()['release'] is False
def test_20_no_promotion(): assert q()['canonical_promotion'] is False
