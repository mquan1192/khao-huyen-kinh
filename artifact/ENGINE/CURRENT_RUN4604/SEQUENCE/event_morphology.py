def rolling_gaps(indices):
    return tuple(b-a for a,b in zip(indices,indices[1:]))
def descriptive_event_profile(indices):
    if not indices:return {'count':0,'gaps':(),'claim':'DESCRIPTIVE_ONLY'}
    gaps=rolling_gaps(indices)
    return {'count':len(indices),'gaps':gaps,'mean_gap':(sum(gaps)/len(gaps) if gaps else None),'claim':'DESCRIPTIVE_ONLY'}
