def qualifies(d):
 return all(v=='FULL_FOR_COMPOSITION_CONTRACT' for v in d['outcomes'].values()) and d['predictive_power']=='NOT_ESTABLISHED' and not d['canonical_promotion']
def voting_allowed(): return False
