from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'HISTORICAL/temporal_profile_c28.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def p(i='P',a=1800,b=1850,j='VN'):return {'profile_id':i,'jurisdiction':j,'valid_from':a,'valid_to':b,'work':'W','witness':'X','authority_class':'PRIMARY_OFFICIAL'}
def test_valid(): assert m.validate(p())['valid']
def test_inverted_rejected(): assert not m.validate(p(a=1900,b=1800))['valid']
def test_jurisdiction_matters(): assert not m.applies(p(),1820,'CN')
def test_overlap_preserved(): assert m.overlapping([p('A'),p('B',1820,1870)],1830,'VN')==['A','B']
def test_contract_preserve_overlap(): assert yaml.safe_load((R/'REGISTRIES/C28_TEMPORAL_PROFILE_CONTRACT_V1.yaml').read_text())['conflict_policy']=='PRESERVE_OVERLAP_NOT_AUTO_RESOLVE'
