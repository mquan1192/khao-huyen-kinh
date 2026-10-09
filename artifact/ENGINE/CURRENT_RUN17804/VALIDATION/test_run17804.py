from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/public_contract.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_known_route(): assert m.route('boot')['status']=='ROUTE_READY'
def test_unknown_blocked(): assert m.route('predict_future')['status']=='UNSUPPORTED_COMMAND'
def test_profile_required(): assert m.route('compute_profile')['status']=='PROFILE_REQUIRED'
def test_envelope_has_state(): assert m.response_envelope('PROFILE_SPECIFIC','P')['capability_state']=='PROFILE_SPECIFIC'
def test_contract_hash_stable(): assert m.contract_hash()==m.contract_hash() and len(m.contract_hash())==64
