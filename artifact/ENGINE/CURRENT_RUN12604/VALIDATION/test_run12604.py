from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'CALENDAR'))
from annual_table_schema_v1 import validate_year_record
BASE={'witness_id':'W','year':1918,'jurisdiction':'NGUYEN','authority':'QINTIANJIAN','source_locator':'p1','transcription_status':'FULL_YEAR_TRANSCRIBED'}
def months(n=12): return [{'month_number':(i%12)+1,'leap_flag':False,'month_size':29 if i%2 else 30,'month_start_ganzhi':'甲子'} for i in range(n)]
def test_valid_12(): r=dict(BASE,months=months()); assert validate_year_record(r)
def test_valid_13_one_leap():
 r=dict(BASE,months=months(13)); r['months'][-1]['month_number']=6; r['months'][-1]['leap_flag']=True; assert validate_year_record(r)
def test_bad_size():
 r=dict(BASE,months=months()); r['months'][0]['month_size']=31
 try: validate_year_record(r)
 except ValueError: pass
 else: raise AssertionError
def test_partial_can_have_no_rows(): assert validate_year_record(dict(BASE,transcription_status='NOT_TRANSCRIBED'))
