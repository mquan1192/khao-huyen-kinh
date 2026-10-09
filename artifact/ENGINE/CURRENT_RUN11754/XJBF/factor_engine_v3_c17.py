from __future__ import annotations
from pathlib import Path
import yaml
HERE=Path(__file__).resolve().parent
class XJBFC17FactorEngine:
    def __init__(self):
        d=yaml.safe_load((HERE/'FACTOR_FORMULAS_XJBF_V4_C17.yaml').read_text(encoding='utf-8'))
        self.records={r['factor']:r for r in d['factors']}
    def _match(self,r,month_index,day_branch,day_ganzhi):
        t=r['rule_type']; q=r['rule']
        if t=='MONTH_BRANCH_LOOKUP': return day_branch==str(q[month_index])
        if t=='MONTH_BRANCH_SET': return day_branch in q[month_index]
        if t=='SEXAGENARY_SET': return day_ganzhi in q
        if t=='DAY_BRANCH_SET': return day_branch in q
        raise ValueError('unsupported '+t)
    def generate(self,*,month_index:int,day_stem:str,day_branch:str):
        if month_index not in range(1,13): raise ValueError('month_index 1..12 required')
        gz=day_stem+day_branch
        hits=[]; prov={}
        for n,r in self.records.items():
            if self._match(r,month_index,day_branch,gz):
                hits.append(n); prov[n]=r['provenance']
        return {'status':'C17_CANDIDATE_FACTORS','profile':'XJBF_SIKU_EDITORIAL_FACTOR_PROFILE_V4_C17','factors':hits,'provenance':prov,'historical_identity_claim':False,'empirical_claim':False}
