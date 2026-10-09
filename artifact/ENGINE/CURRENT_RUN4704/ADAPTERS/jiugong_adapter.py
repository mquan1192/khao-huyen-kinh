RAW_DADAILI='二九四七五三六一八'
LOSHU_GRID=((4,9,2),(3,5,7),(8,1,6))
def flatten(grid=LOSHU_GRID): return tuple(x for row in grid for x in row)
def mirror_horizontal(grid=LOSHU_GRID): return tuple(tuple(reversed(r)) for r in grid)
def project_mod9(n): return ((int(n)-1)%9)+1
def jiugong_features(values,*,projection_profile=None):
    if projection_profile!='RESEARCH_MOD9_V1': return {'status':'BLOCKED_PROJECTION_PROFILE'}
    return {'status':'RESOLVED','profile':projection_profile,'palaces':tuple(project_mod9(v) for v in values),'traditional_identity_claim':False}
