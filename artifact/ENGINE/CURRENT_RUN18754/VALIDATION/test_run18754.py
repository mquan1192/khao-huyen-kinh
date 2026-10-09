from pathlib import Path
import hashlib,yaml
R=Path(__file__).resolve().parents[2];F=yaml.safe_load((R/'RELEASE/RC_FREEZE_V1.yaml').read_text())
def test_freeze_status(): assert F['status']=='FROZEN'
def test_no_feature_creep(): assert F['feature_creep'] is False
def test_all_frozen_files_match(): assert all(hashlib.sha256((R/p).read_bytes()).hexdigest()==h for p,h in F['frozen_files'].items())
def test_public_api_frozen(): assert 'RELEASE_RUNTIME/public_api.py' in F['frozen_files']
def test_allowed_fix_classes(): assert set(F['allowed_changes_after_freeze'])=={'P0_FIX','P1_ENABLED_SCOPE_FIX','DOC_TEST_PARITY_FIX','PACKAGING_INTEGRITY_FIX'}
