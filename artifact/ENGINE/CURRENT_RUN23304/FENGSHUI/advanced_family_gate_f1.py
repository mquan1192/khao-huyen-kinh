def gate(family,profile=None,witness=None):
 if family not in {'SAN_HE','SAN_YUAN_XUAN_KONG','FLYING_STAR'}:return {'state':'NOT_THIS_GATE'}
 if not profile or not witness:return {'state':'BLOCKED_BY_PROFILE_OR_WITNESS','family':family}
 return {'state':'RESEARCH_PROFILE_ONLY','family':family,'profile':profile,'witness':witness,'executable':False}
