from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ORCHESTRATION/delta_guard_c25.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C25_DEBT_DELTA_V1.yaml').read_text(encoding='utf-8'))
def test_calendar_stays_blocked(): assert d()['delta']['Historical Vietnam Calendar']['after']=='BLOCKED_BY_TABLE'
def test_fushe_ready_not_full(): assert d()['delta']['XJBF 伏社日']['after']=='OPERATOR_READY_PROFILE_SPECIFIC'
def test_ziqi_not_generic(): assert d()['delta']['Qizheng 紫氣']['after'].startswith('PROFILE_SPLIT')
def test_bad_jump_rejected(): assert m.valid_delta('BLOCKED_BY_SOURCE','FULL','x') is False
def test_evidence_required(): assert m.valid_delta('PARTIAL','PROFILE_SPECIFIC','') is False
