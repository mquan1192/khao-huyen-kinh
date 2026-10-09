BLOCK={'PROFILE_CONFLICT','AUTHORITY_CONFLICT','JURISDICTION_CONFLICT','CLAIM_CLASS_CONFLICT'}
def compose(claims):
 conflicts=sorted({c.get('conflict') for c in claims if c.get('conflict') in BLOCK})
 profiles=sorted({c.get('profile') for c in claims if c.get('profile')})
 families={c.get('family') for c in claims if c.get('family')}
 if conflicts:return {'state':'BLOCKED_CONFLICT','conflicts':conflicts,'members':[c['id'] for c in claims]}
 # within a family, multiple explicit profiles are not auto-resolved
 if len(families)==1 and len(profiles)>1:return {'state':'PROFILE_SPLIT','profiles':profiles,'members':[c['id'] for c in claims]}
 return {'state':'COMPOSABLE_COMPONENTS','members':[c['id'] for c in claims],'profiles':profiles}
