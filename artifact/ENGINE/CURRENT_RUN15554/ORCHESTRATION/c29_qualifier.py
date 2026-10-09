def ready_framework(d):return all(v=='READY' for v in d['readiness'].values())
def empirical_claim_allowed(d):return d.get('real_dataset')!='ABSENT' and d.get('predictive_claim_eligible') is True
