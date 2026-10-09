import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parents[1]/'QUALIFICATION'))
import grand_closure_o3 as G
import pytest
CHECKS=['active_line_is_v0','canonical_promotion_false','release_action_none','empirical_honesty','prediction_honesty','historical_calendar_blocked','majority_vote_false','conflicts_preserved','debt_preserved','run32055_unopened']
@pytest.mark.parametrize('k',CHECKS)
def test_terminal_checks(k): assert G.qualify()['checks'][k] is True
@pytest.mark.parametrize('domain',['trach_nhat_future','ziwei','bazi','liuyao','feng_shui_bat_trach','sequence_intelligence','unified_consultation','historical_vietnam_calendar','feng_shui_san_he','feng_shui_xuan_kong'])
def test_capability_explicit(domain):
    x=G.qualify()['capability_matrix']['capabilities'][domain]; assert 'state' in x and 'usable' in x
@pytest.mark.parametrize('name',['state','checks','capability_matrix','debt','conflicts','release','promotion','state','release','promotion'])
def test_closure_envelope(name): assert name in G.qualify()
