import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'CALENDAR'))
from witness_inventory import *
def test_01_a(): assert witness('A1237')['calendar_pages']==120
def test_02_a_span(): assert witness('A1237')['span']=='1740-1883'
def test_03_a_err(): assert witness('A1237')['errors']=='KNOWN_MANY'
def test_04_r(): assert witness('R2200')['span']=='1544-1903'
def test_05_r_bound(): assert '1850' in witness('R2200')['boundary']
def test_06_v(): assert witness('VHV2814')['year']==1918
def test_07_v_pages(): assert witness('VHV2814')['pages']==38
def test_08_v_type(): assert witness('VHV2814')['type']=='OFFICIAL_ANNUAL_PRINT'
def test_09_a_not(): assert not full_year_ready('A1237')
def test_10_r_not(): assert not full_year_ready('R2200')
def test_11_v_not(): assert not full_year_ready('VHV2814')
def test_12_none(): assert any_ready() is False
