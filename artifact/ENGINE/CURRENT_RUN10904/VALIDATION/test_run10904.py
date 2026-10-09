import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from vhv2814_metadata import *
def test_01_mark(): assert metadata()['shelfmark']=='VHv.2814'
def test_02_year(): assert metadata()['year']==1918
def test_03_reign(): assert metadata()['reign']=='Khải Định 3'
def test_04_cycle(): assert metadata()['cyclical_year']=='Mậu Ngọ'
def test_05_pages(): assert metadata()['pages']==38
def test_06_official(): assert metadata()['official_issue'] is True
def test_07_not_trans(): assert metadata()['table_transcribed'] is False
def test_08_state(): assert extraction_state().endswith('NOT_MACHINE_TRANSCRIBED')
def test_09_not_ready(): assert conversion_ready() is False
def test_10_copy():
 x=metadata();x['pages']=0;assert metadata()['pages']==38
def test_11_keys(): assert len(metadata())==7
def test_12_no_claim(): assert 'TRANSCRIBED' in extraction_state()
