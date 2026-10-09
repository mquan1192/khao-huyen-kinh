RANK={'PRIMARY_PHYSICAL':4,'PRIMARY_DIGITAL_TRANSCRIPTION':3,'LATER_TRANSMITTED':2,'SECONDARY':1,'UNVERIFIED':0}
def combine(claims):
 if not claims:return {'status':'UNVERIFIED','grade':0}
 g=min(RANK.get(x.get('source_tier','UNVERIFIED'),0) for x in claims);conflict=any(x.get('conflict') for x in claims)
 return {'status':'CONFLICT_PRESERVED' if conflict else 'SUPPORTED_AT_WEAKEST_LINK','grade':g}
def majority_resolves_conflict(): return False
