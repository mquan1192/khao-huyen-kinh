from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12354/REGISTRIES/ZIWEI_C19_SOURCE_RECOVERY_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_jielan_stays_blocked(): assert d()['items']['JIELAN_1581']['capability_state']=='BLOCKED_BY_SOURCE'
def test_quanshu_profile_specific(): assert d()['items']['QUANSHU_WIKISOURCE']['capability_state']=='PROFILE_SPECIFIC'
def test_drift_preserved(): assert d()['items']['FENGGAO_DOC_CODE_DRIFT']['resolution']=='DOC_CODE_DRIFT_PRESERVED'
def test_no_retrojection(): assert d()['items']['TIANCAI_TIANSHOU']['jielan_historical_identity']=='NOT_ESTABLISHED'
