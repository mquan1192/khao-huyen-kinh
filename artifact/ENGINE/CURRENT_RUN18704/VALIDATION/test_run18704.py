from pathlib import Path
import json,yaml
R=Path(__file__).resolve().parents[2]
def test_version(): assert json.loads((R/'RELEASE/RELEASE_MANIFEST.json').read_text())['version']=='0.9.0-rc1'
def test_no_predictive(): assert json.loads((R/'RELEASE/RELEASE_MANIFEST.json').read_text())['predictive_claim'] is False
def test_contract(): assert yaml.safe_load((R/'RELEASE/COMPATIBILITY.yaml').read_text())['public_contract']=='1.0'
def test_changelog(): assert '0.9.0-rc1' in (R/'RELEASE/CHANGELOG.md').read_text()
def test_source_snapshot(): assert 'release_modules' in yaml.safe_load((R/'RELEASE/SOURCE_PROFILE_SNAPSHOT.yaml').read_text())
