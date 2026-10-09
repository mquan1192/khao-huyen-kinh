from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/claim_firewall_v4.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def base(): return {'claim_class':'COMPUTATIONAL_FACT','evidence_chain_complete':True,'capability_state':'PROFILE_SPECIFIC','profile_specific':True,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
def test_incomplete_evidence():
 c=base();c['evidence_chain_complete']=False;assert m.evaluate(c)['reason']=='EVIDENCE_CHAIN_INCOMPLETE'
def test_access_restricted_passage():
 c=base();c.update(source_access_state='ACCESS_RESTRICTED',claim_requires_direct_passage=True);assert m.evaluate(c)['reason']=='DIRECT_PASSAGE_NOT_RECOVERED'
def test_profile_not_universal():
 c=base();c['universal']=True;assert m.evaluate(c)['reason']=='PROFILE_SPECIFIC_NE_UNIVERSAL'
def test_no_dataset_empirical():
 c=base();c['claim_class']='EMPIRICAL_CLAIM';assert m.evaluate(c)['reason']=='NO_REAL_DATASET'
def test_supported_computational_profile_claim(): assert m.evaluate(base())['allowed'] is True
