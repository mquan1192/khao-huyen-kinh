import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'TRACH_NHAT'))
sys.path.insert(0,str(ROOT/'CALENDAR'))
sys.path.insert(0,str(ROOT/'DLR'))
import yaml
from trach_nhat_engine import TrachNhatEngine
from calendar_oracle import VietnamCalendarOracle
from dlr_selector import DLRInput, select_branch

def test_action_list_counts():
    d=yaml.safe_load((ROOT/'TRACH_NHAT/ACTION_TAXONOMY_XJBF_V11.yaml').read_text(encoding='utf-8'))
    assert len(d['lists']['ROYAL_67'])==67
    assert len(d['lists']['CIVIL_37'])==37
    assert len(d['lists']['TONGSHU_60'])==60

def test_action_rule_no_silent_inference():
    e=TrachNhatEngine()
    x=e.evaluate('不存在的事', ['天徳'])
    assert x.data_status=='MISSING_RULE'

def test_wedding_raw_both_and_adjudication():
    e=TrachNhatEngine()
    x=e.evaluate('嫁娶',['天徳','月破'])
    assert x.raw_state=='BOTH'
    assert x.adjudicated_state=='UNADJUDICATED'
    y=e.evaluate('嫁娶',['天徳','月破'],balance_class='MIDDLE',has_de=True)
    assert y.adjudicated_state=='YI_ONLY'

def test_calendar_routes():
    o=VietnamCalendarOracle()
    assert o.route(1700,'Nam Hà')['profile']['profile_id']=='VN_NGUYEN_LORDS_VAN_TOAN'
    assert o.route(1700,'Bắc Hà')['profile']['profile_id']=='VN_LE_TRINH_KHAM_THU'
    assert o.route(1795,'Tây Sơn')['profile']['profile_id']=='VN_TAY_SON_THOI_HIEN'
    assert o.route(1820,'Nguyễn dynasty')['profile']['profile_id']=='VN_NGUYEN_HIEP_KY'
    assert o.route(1700,'Vietnam')['status']=='UNRESOLVED'

def test_dlr_direct_precedence_and_ties():
    assert select_branch(DLRInput(direct_lower_over_upper=1))['preferred']=='XIA_KE_SHANG'
    assert select_branch(DLRInput(direct_lower_over_upper=1,direct_upper_over_lower=3))['preferred']=='XIA_KE_SHANG'
    assert select_branch(DLRInput(direct_upper_over_lower=2))['status']=='BLOCKED_NEEDS_BIYONG_SHEHAI'
    assert select_branch(DLRInput(direct_upper_over_lower=2,direct_candidates_resolved_by_biyong=True))['branch']=='BIYONG'

def test_dlr_remote_and_fallback():
    assert select_branch(DLRInput(remote_shen_ke_ri=1))['branch']=='YAOKE_SHEN_KE_RI'
    assert select_branch(DLRInput(remote_ri_ke_shen=1))['branch']=='YAOKE_RI_KE_SHEN'
    assert select_branch(DLRInput(incomplete_four_lessons=True))['branch']=='BIEZE'
    assert select_branch(DLRInput())['branch']=='MAOXING'
    assert select_branch(DLRInput(special_state='FUYIN'))['branch']=='FUYIN'
