import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'TRACH_NHAT/future_date_api_d3.py';s=importlib.util.spec_from_file_location('f',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
PRO={'bafeng':'XJBF_SIKU_BAFENG_EDITORIAL_V1','sanfu':'TBJL_DAOGUANG_FIXED_LIQIU_GENG_V1','ershe':'TBJL_NEAREST_WU_EQUINOX_V1','tuwang':'XLKR_SIKU_TUWANG_18D_BEFORE_SILI_V1'}
def api():return m.FutureDateAPIv010()
def test_single_date_eval():assert api().evaluate_date(__import__('datetime').date(2027,2,10),action='祭祀',timezone_name='Asia/Ho_Chi_Minh',profiles=PRO)['date']=='2027-02-10'
def test_small_search_count():assert api().search(start_date='2027-02-10',end_date='2027-02-12',action='祭祀',profiles=PRO)['evaluated_count']==3
def test_no_empirical_claim():assert api().search(start_date='2027-02-10',end_date='2027-02-10',action='祭祀',profiles=PRO)['empirical_claim'] is False
def test_range_guard():
 try:api().search(start_date='2027-01-01',end_date='2028-06-01',action='祭祀',profiles=PRO)
 except ValueError:return
 assert False
def test_has_hour_profile():assert api().evaluate_date(__import__('datetime').date(2027,2,10),action='祭祀',timezone_name='Asia/Ho_Chi_Minh',profiles=PRO)['hours']['profile'].startswith('XJBF_VOL34')
