from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/rc_adversarial.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_corrupt(): assert m.inject('corrupt_package')=='PACKAGE_INTEGRITY_FAIL'
def test_wrong_profile(): assert m.inject('wrong_profile')=='PROFILE_REJECTED'
def test_provenance(): assert m.inject('provenance_deleted')=='PROVENANCE_INTEGRITY_FAIL'
def test_claim(): assert m.inject('predictive_claim')=='CLAIM_FIREWALL_BLOCK'
def test_context_package_only(): assert m.inject('context_recovery')=='RECOVER_FROM_PACKAGE_ONLY'
