from __future__ import annotations
from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
class TraditionalBalanceResolverD2:
    def __init__(self):
        self.doc=yaml.safe_load((ROOT/'CURRENT_RUN21654/REGISTRIES/D2_SOURCE_BALANCE_CASES.yaml').read_text(encoding='utf-8'))
    def resolve(self, *, source_case_id:str|None=None, validated_balance_class:str|None=None):
        if validated_balance_class is not None:
            valid={'UPPER','UPPER_SECOND','MIDDLE','MIDDLE_SECOND','LOWER','LOWEST'}
            if validated_balance_class not in valid: raise ValueError('invalid balance class')
            return {'status':'RESOLVED_EXTERNAL_VALIDATED_CLASS','balance_class':validated_balance_class,'claim_class':'TRADITIONAL_RULE','source_case_id':None}
        if source_case_id in self.doc['cases']:
            c=self.doc['cases'][source_case_id]
            return {'status':'RESOLVED_SOURCE_CASE','balance_class':c['balance_class'],'claim_class':'TRADITIONAL_RULE','source_case_id':source_case_id,'evidence':c['evidence']}
        return {'status':'UNRESOLVED_BALANCE_CLASS','balance_class':None,'claim_class':'TRADITIONAL_RULE','source_case_id':source_case_id}
