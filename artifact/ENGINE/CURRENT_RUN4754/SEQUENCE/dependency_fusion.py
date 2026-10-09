def dependency_adjusted_support(signals):
    groups={}
    for s in signals:
        if s.get('status')!='ELIGIBLE': continue
        dep=tuple(sorted(s.get('dependencies',())))
        groups.setdefault(dep,[]).append(float(s['score']))
    # each dependency-family contributes at most one mean support; no naive method count
    supports=[sum(v)/len(v) for v in groups.values()]
    return {'families':len(supports),'support':sum(supports)/len(supports) if supports else None,'naive_additive_forbidden':True}
