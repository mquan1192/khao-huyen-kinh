from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/release_claim_firewall.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_empirical_blocked(): assert m.evaluate(claim_class='EMPIRICAL_CLAIM',profile='P')['reason']=='NO_PROSPECTIVE_EMPIRICAL_BASIS'
def test_disabled_blocked(): assert m.evaluate(enabled=False)['reason']=='CAPABILITY_DISABLED'
def test_profile_required(): assert m.evaluate(capability_state='PROFILE_SPECIFIC')['reason']=='PROFILE_REQUIRED_FOR_CLAIM'
def test_predictive_wording_blocked(): assert m.evaluate(profile='P',text='validated probability')['reason']=='PREDICTIVE_WORDING_BLOCKED'
def test_bounded_allowed(): assert m.evaluate(profile='P',text='computational result')['allowed']
