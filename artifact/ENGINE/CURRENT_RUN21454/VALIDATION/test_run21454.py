import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'XJBF/special_context_engine_d1.py'; S=importlib.util.spec_from_file_location('s',P); M=importlib.util.module_from_spec(S);S.loader.exec_module(M)
def test_sanfu_counts_geng_day_itself():
    r=M.sanfu_days(xiazhi_day=100,xiazhi_sex=6,liqiu_day=150,liqiu_sex=6,profile=M.SANFU_PROFILE); assert r=={'初伏':120,'中伏':130,'末伏':150}
def test_ershe_fifth_wu():
    r=M.ershe_days(profile=M.ERSHE_FIFTH_WU_PROFILE,lichun_day=10,lichun_sex=4,liqiu_day=200,liqiu_sex=4); assert r['春社']==[50] and r['秋社']==[240]
def test_ershe_nearest_can_be_tie(): assert M.nearest_stem_days(100,9)==[95,105]
def test_tuwang_18_days(): assert M.tuwang_intervals(lichun_day=100,lixia_day=200,liqiu_day=300,lidong_day=400,profile=M.TUWANG_PROFILE)['立春前']==(82,99)
def test_context_requires_profiles_when_absent():
    r=M.build_special_context(day_ordinal=90); assert len(r['unresolved'])==2 and r['empirical_claim'] is False
