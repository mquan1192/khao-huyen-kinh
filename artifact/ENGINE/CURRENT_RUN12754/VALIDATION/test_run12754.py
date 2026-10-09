from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'CALENDAR'))
from historical_conversion_v1 import build_lunar_year_index
def test_blocks_partial():
 try: build_lunar_year_index({'transcription_status':'NOT_TRANSCRIBED'})
 except RuntimeError as e: assert str(e)=='BLOCKED_BY_TABLE'
 else: raise AssertionError
def test_small_valid_fixture_length():
 months=[{'month_number':i+1,'leap_flag':False,'month_size':29,'month_start_ganzhi':'甲子'} for i in range(12)]
 out=build_lunar_year_index({'transcription_status':'FULL_YEAR_TRANSCRIBED','months':months}); assert len(out)==348
def test_bad_ganzhi():
 months=[{'month_number':i+1,'leap_flag':False,'month_size':29,'month_start_ganzhi':'甲甲'} for i in range(12)]
 try: build_lunar_year_index({'transcription_status':'FULL_YEAR_TRANSCRIBED','months':months})
 except ValueError: pass
 else: raise AssertionError
def test_no_fake_date_anchor():
 months=[{'month_number':i+1,'leap_flag':False,'month_size':30,'month_start_ganzhi':'甲子'} for i in range(12)]
 assert build_lunar_year_index({'transcription_status':'FULL_YEAR_TRANSCRIBED','months':months})[0]['offset']==0
