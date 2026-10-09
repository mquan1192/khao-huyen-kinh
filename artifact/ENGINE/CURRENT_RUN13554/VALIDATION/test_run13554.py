from pathlib import Path
import yaml
P=Path(__file__).resolve().parents[1]/'REGISTRIES/QIZHENG_SPECIAL_POINTS_C23_V1.yaml'
def d(): return yaml.safe_load(P.read_text(encoding='utf-8'))
def test_nodes_profile_specific(): assert d()['items']['nodes']['state']=='PROFILE_SPECIFIC_REQUIRED'
def test_apogee_profile_specific(): assert d()['items']['apogee']['state']=='PROFILE_SPECIFIC_REQUIRED'
def test_ziqi_not_faked(): assert d()['items']['紫氣']['state']=='BLOCKED_BY_OPERATOR'
def test_house_named_profile_required(): assert d()['items']['houses']['state']=='PROFILE_SPECIFIC_REQUIRED'
def test_empirical_unchanged(): assert d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
