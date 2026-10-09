def compose(matches,explicit_precedence=None):
    active=[m for m in matches if m.get('matched')]
    if not active: return {'state':'NO_MATCH','labels':[]}
    if len(active)==1: return {'state':'SINGLE_RULE','labels':[active[0]['name']]}
    if explicit_precedence:
        order={name:i for i,name in enumerate(explicit_precedence)}
        if all(x['name'] in order for x in active): return {'state':'SOURCE_PRECEDENCE_APPLIED','labels':[x['name'] for x in sorted(active,key=lambda x:order[x['name']])]}
    return {'state':'MULTIPLE_MATCHES_PRECEDENCE_UNRESOLVED','labels':[x['name'] for x in active]}
def invent_precedence_allowed(): return False
def majority_vote_allowed(): return False
