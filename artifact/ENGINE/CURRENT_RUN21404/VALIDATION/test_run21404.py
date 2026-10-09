from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def split(): return yaml.safe_load((ROOT/'CURRENT_RUN21404/REGISTRIES/NEW_KNOWLEDGE_CANDIDATE_BAFENG_PROFILE_SPLIT.yaml').read_text(encoding='utf-8'))
def req(): return yaml.safe_load((ROOT/'CURRENT_RUN21404/REGISTRIES/D1_FACTOR_REQUIREMENTS.yaml').read_text(encoding='utf-8'))
def test_new_knowledge_candidate(): assert split()['status']=='NEW_KNOWLEDGE_CANDIDATE'
def test_no_default_resolution(): assert 'PROFILE_SPLIT' in str(split()['resolution'])
def test_two_bafeng_profiles(): assert len(split()['evidence'])==2
def test_requirements_cover_129(): assert len(req()['factors'])==129
def test_no_canonical_mutation(): assert split()['canonical_mutation'] is False
