from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/module_qualifier.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_qizheng_relative(): assert m.qizheng('RELATIVE_ZIQI_PROFILE')['status']=='RELEASE_PATH_ALLOWED'
def test_qizheng_absolute_block(): assert m.qizheng('ABSOLUTE_ZIQI_CHART')['status']=='UNSUPPORTED_PATH_BLOCKED'
def test_xjbf_inventory(): assert m.xjbf('RULE_BODY_INVENTORY','P')['inventory']=='129/129'
def test_xjbf_no_universal(): assert m.xjbf('UNIVERSAL_129_OPERATOR_ENGINE')['status']=='OVERCLAIM_BLOCKED'
def test_xjbf_profile_required(): assert m.xjbf('RULE_BODY_INVENTORY')['status']=='PROFILE_REQUIRED'
