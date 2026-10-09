from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'EVIDENCE/multi_domain_witness_gate_c31.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C31_TARGETED_WITNESS_RECOVERY_V1.yaml').read_text())
def test_taiyi_passage_gate(): assert m.taiyi_ready({'direct_text':True,'chapter':'卷一','passage':'推太乙所在法'})
def test_qizheng_absolute_requires_epoch_calendar(): assert not m.qizheng_absolute_ready({'relative_rule':True,'epoch_mapping':False,'calendar_mapping':False})
def test_fengshui_requires_named_profile_fields(): assert m.fengshui_profile_ready({'family':'X','work':'Y','witness':'Z','version':'V','formula':'F'}) and not m.fengshui_profile_ready({'family':'X'})
def test_no_generic_fengshui(): assert not m.generic_fengshui_allowed() and d()['feng_shui']['generic_engine'] is False
def test_no_predictive_claim(): assert not m.predictive_claim_allowed()
