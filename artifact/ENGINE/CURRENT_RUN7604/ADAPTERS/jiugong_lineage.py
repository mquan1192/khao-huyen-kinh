"""Run7604: keep textual sequence, grid orientation and numeric projection distinct."""
RAW_SEQUENCE='二九四七五三六一八'
GRID=((4,9,2),(3,5,7),(8,1,6))
def flatten(g=GRID):return tuple(x for r in g for x in r)
def project_mod9(values):return tuple(((int(v)-1)%9)+1 for v in values)
def envelope(values,projection=None):
 if projection is None:return {'status':'RAW_ONLY','raw_grid':GRID,'projection':None,'historical_identity_claim':False}
 if projection!='RESEARCH_MOD9_V1':return {'status':'BLOCKED_UNKNOWN_PROJECTION'}
 return {'status':'RESOLVED_RESEARCH_PROJECTION','projection':project_mod9(values),'historical_identity_claim':False,'predictive_claim':False}
