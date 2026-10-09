from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12504/REGISTRIES/C19_TARGETED_SOURCE_RECOVERY_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_qimen_blocked(): assert d()['domains']['QIMEN']['auto_ju_operator']=='BLOCKED_BY_SOURCE'
def test_taiyi_source_path_open(): assert d()['domains']['TAIYI']['arithmetic_operator']=='PARTIAL_SOURCE_AVAILABLE'
def test_qizheng_boundary(): assert d()['domains']['QIZHENG']['state']=='COMPUTATIONAL_ONLY'
def test_no_generic_fengshui(): assert d()['domains']['FENGSHUI']['generic_engine']=='PROHIBITED'
