\
from pathlib import Path
import importlib.util,yaml,pytest
R=Path(__file__).resolve().parents[1]; s=importlib.util.spec_from_file_location('m',R/'XJBF/fushe_operator_c26.py'); m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def reg(): return yaml.safe_load((R/'REGISTRIES/C26_XJBF_FUSHE_OPERATOR_V1.yaml').read_text(encoding='utf-8'))
def test_inventory_129_named_profile_not_universal(): assert reg()['inventory_effect']['candidate_labels_with_materialized_rule_body']=='129/129' and reg()['inventory_effect']['universal_executable_operators']=='NOT_CLAIMED'
def test_xiazhi_geng_is_inclusive_third_and_fourth(): assert m.sanfu_days(100,6,150,1)=={'初伏':120,'中伏':130,'末伏':155}
def test_ershe_nearest_wu(): assert m.nearest_stem_days(200,2)==[202]
def test_ershe_tie_is_preserved(): assert m.nearest_stem_days(200,9)==[195,205]
def test_explicit_profile_required():
    with pytest.raises(ValueError): m.fushe_days(xiazhi_day=1,xiazhi_sex=0,liqiu_day=2,liqiu_sex=0,chunfen_day=3,chunfen_sex=0,qiufen_day=4,qiufen_sex=0,profile='')
