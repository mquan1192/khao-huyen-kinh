REQUIRED_GATES=('regression','static','checksum','fresh_unzip','cold_boot','claim_firewall','guardian','public_scope','provenance')

def qualify(*,p0=0,enabled_p1=0,gates=None,user_release_approved=False,feature_creep=False,canonical_promotion=False,predictive_claim=False):
    gates = dict(gates or {})
    failed=[g for g in REQUIRED_GATES if gates.get(g) is not True]
    blockers=[]
    if p0: blockers.append(f'P0_OPEN:{p0}')
    if enabled_p1: blockers.append(f'ENABLED_P1_OPEN:{enabled_p1}')
    if feature_creep: blockers.append('FEATURE_CREEP')
    if canonical_promotion: blockers.append('CANONICAL_PROMOTION_OUT_OF_SCOPE')
    if predictive_claim: blockers.append('PREDICTIVE_CLAIM_FORBIDDEN')
    blockers += [f'GATE_FAIL:{g}' for g in failed]
    if blockers:
        return {'state':'RELEASE_BLOCKED_WITH_EXACT_BLOCKERS','blockers':tuple(blockers),'canonical_promotion':False,'predictive_claim':False}
    return {
        'state':'STANDALONE_RESEARCH_RELEASE_VERIFIED' if user_release_approved else 'RELEASE_CANDIDATE_VERIFIED',
        'version':'1.0.0',
        'canonical_promotion':False,
        'predictive_claim':False,
        'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET',
        'next_run_opened':False,
    }

def release_scope():
    return ('ziwei','qimen','dlr','taiyi','qizheng','xjbf','feng_shui','composition')

def disabled_scope():
    return ('historical_vietnam_calendar',)
