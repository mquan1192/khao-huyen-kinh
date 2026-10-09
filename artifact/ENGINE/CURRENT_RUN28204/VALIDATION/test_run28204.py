from pathlib import Path
import yaml
B=Path(__file__).resolve().parents[2];D=yaml.safe_load((B/'CURRENT_RUN28204/REGISTRIES/K3_LIUYAO_WITNESS_PROFILE_V1.yaml').read_text())
def test_two_profiles(): assert len(D['profiles'])==2
def test_main(): assert D['profiles']['ZENSHAN_BUYI_MAIN_K3']['witness_layer']=='MAIN_TEXT'
def test_augmented(): assert D['profiles']['ZENSHAN_BUYI_WIKISOURCE_AUGMENTED_NAJIA_K3']['witness_layer']=='LATER_EDITORIAL_ADDITION'
def test_no_retroject(): assert 'NOT_RETROJECTED' in D['profiles']['ZENSHAN_BUYI_WIKISOURCE_AUGMENTED_NAJIA_K3']['historical_identity']
def test_boundary(): assert 'NOT_EMPIRICAL' in D['claim_boundary']
