"""Run6704: source-reproduction golden cases are not empirical truth claims."""
from dataclasses import dataclass
@dataclass(frozen=True)
class GoldenCase:
    case_id:str; witness_profile:str; input:dict; expected:dict; source_locator:str; purpose:str='SOURCE_REPRODUCTION'; empirical_truth:bool=False

def evaluate(case:GoldenCase, actual:dict)->dict:
    passed=actual==case.expected
    return {'case_id':case.case_id,'passed':passed,'purpose':case.purpose,'empirical_truth':case.empirical_truth,'profile':case.witness_profile}

def validate_case(case:GoldenCase):
    if case.purpose!='SOURCE_REPRODUCTION': raise ValueError('unsupported golden purpose')
    if case.empirical_truth: raise ValueError('source reproduction case cannot assert empirical truth')
    if not case.witness_profile or not case.source_locator: raise ValueError('provenance required')
    return True
