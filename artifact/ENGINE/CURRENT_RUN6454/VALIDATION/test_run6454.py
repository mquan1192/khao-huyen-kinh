import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path[:0]=[str(R/'CURRENT_RUN6454'/'ZIWEI'),str(R/'CURRENT_RUN4404'/'ZIWEI')]
from seed_table_hardened import *
from ziwei_natal_core import ZIWEI_SEED_TABLE

def test_01_duplicate_day(): assert raw_anomaly_report()['duplicate_day']==9
def test_02_missing_day(): assert raw_anomaly_report()['missing_day']==5
def test_03_duplicate_branches(): assert raw_anomaly_report()['duplicate_branches']==('辰','寅')
def test_04_raw_day5_blocked():
 try: raw_cell(3,5)
 except RuntimeError: pass
 else: raise AssertionError
def test_05_raw_day9_blocked():
 try: raw_cell(3,9)
 except RuntimeError: pass
 else: raise AssertionError
def test_06_reconstructed_day5(): assert reconstructed_cell(3,5,reconstructed_table=ZIWEI_SEED_TABLE).value['紫微']=='寅'
def test_07_warning(): assert any('day 5' in x for x in reconstructed_cell(3,5,reconstructed_table=ZIWEI_SEED_TABLE).warnings)
def test_08_fire_day1(): assert reconstructed_cell(6,1,reconstructed_table=ZIWEI_SEED_TABLE).value['紫微']=='酉'
def test_09_profile_id(): assert reconstructed_cell(2,1,reconstructed_table=ZIWEI_SEED_TABLE).profile_id==REC
def test_10_not_scan(): assert reconstructed_cell(2,1,reconstructed_table=ZIWEI_SEED_TABLE).scan_verified is False
def test_11_not_same_identity(): assert profiles_same_identity() is False
def test_12_invalid_day():
 try: reconstructed_cell(2,31,reconstructed_table=ZIWEI_SEED_TABLE)
 except ValueError: pass
 else: raise AssertionError
