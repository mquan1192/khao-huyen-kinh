INCOMPATIBLE={('TRADITIONAL_RULE','ASTRONOMICAL_FACT'),('HISTORICAL_CLAIM','PREDICTIVE_CLAIM'),('COMPUTATIONAL_FACT','EMPIRICAL_CLAIM')}
def compatible(a,b): return (a,b) not in INCOMPATIBLE and (b,a) not in INCOMPATIBLE
def component_summary(claims):
    classes=sorted({c['claim_class'] for c in claims})
    for i,a in enumerate(classes):
        for b in classes[i+1:]:
            if not compatible(a,b): return {'state':'CLAIM_CLASS_CONFLICT','classes':classes,'probability':None}
    return {'state':'COMPONENT_SUMMARY_ONLY','classes':classes,'claim_count':len(claims),'probability':None}
def votes_to_probability(votes): raise ValueError('count/majority cannot be converted to probability')
