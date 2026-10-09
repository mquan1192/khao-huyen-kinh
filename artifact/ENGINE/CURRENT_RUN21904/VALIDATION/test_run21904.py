from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
def d():return yaml.safe_load((R/'CURRENT_RUN21904/REGISTRIES/D3_FUTURE_DATE_API_CONTRACT.yaml').read_text())
def test_profile():assert d()['profile'].startswith('MODERN_VIETNAM')
def test_max_range():assert d()['defaults']['max_range_days']==400
def test_historical_guard():assert any('historical' in x.lower() for x in d()['hard_guards'])
def test_outputs_hours():assert 'hour_suggestions' in d()['outputs']
def test_profiles_explicit():assert 'bafeng_profile' in d()['profiles_required']
