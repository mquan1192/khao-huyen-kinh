from __future__ import annotations
DE_FACTORS={'天徳','月徳','天徳合','月徳合'}
class FormalDateRankerD2:
    """Deterministic prioritizer. FORMAL_MODEL only; not a traditional six-level classifier and not predictive."""
    TIER={'YI_ONLY':4,'YI_WITH_RETAINED_SPECIAL_JI':3,'PERMISSIVE_NO_POSITIVE_CLAIM':2,'NO_ASSERTION':1,'JI_ONLY':0,'ALL_AFFAIRS_JI':-2,'NO_AUTO_PICK':-3,'YI_AND_JI':-1}
    def score(self, *, adjudication:dict, matched_yi:list, matched_ji:list, active_factors:list, unresolved_count:int=0):
        pub=adjudication['publication']; tier=self.TIER.get(pub,-4)
        de=sum(1 for x in DE_FACTORS if x in active_factors)
        key=(tier, len(set(matched_yi)), de, -len(set(matched_ji)), -unresolved_count)
        eligible=pub in {'YI_ONLY','YI_WITH_RETAINED_SPECIAL_JI'} and unresolved_count==0
        return {'model':'FORMAL_DATE_RANKER_D2_V0_10_DEV','claim_class':'FORMAL_MODEL','traditional_identity':False,'predictive_claim':False,'rank_key':key,'auto_pick_eligible':eligible,'publication':pub}
    def rank(self, candidates:list):
        out=[]
        for c in candidates:
            r=self.score(**c['ranking_inputs']); out.append({**c,'ranking':r})
        return sorted(out,key=lambda x:x['ranking']['rank_key'],reverse=True)
