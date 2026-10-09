from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'SOURCE/source_profile_gate_c25.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C25_XJBF_QIZHENG_RECOVERY_V1.yaml').read_text(encoding='utf-8'))
def test_fushe_rule_recovered(): assert d()['xjbf']['伏社日']['state']=='RULE_BODY_RECOVERED_PROFILE_REQUIRED'
def test_sanfu_has_three_parts(): assert '第三庚' in d()['xjbf']['伏社日']['sanfu_rule'] and '立秋後初庚' in d()['xjbf']['伏社日']['sanfu_rule']
def test_ershe(): assert '近戊' in d()['xjbf']['伏社日']['ershe_rule']
def test_ziqi_split(): assert len(d()['qizheng']['紫氣']['profiles'])==2
def test_no_genericize(): assert m.can_genericize(d()['qizheng']['紫氣']) is False
