def gate(*,p0=0,enabled_p1=0,regression=True,checksum=True,fresh_unzip=True,claim_firewall=True,guardian=True,capability_honesty=True,provenance=True,empirical_claim=False):
 checks={'P0_ZERO':p0==0,'ENABLED_P1_ZERO':enabled_p1==0,'REGRESSION':regression,'CHECKSUM':checksum,'FRESH_UNZIP':fresh_unzip,'CLAIM_FIREWALL':claim_firewall,'GUARDIAN':guardian,'CAPABILITY_HONESTY':capability_honesty,'PROVENANCE':provenance,'NO_EMPIRICAL_OVERCLAIM':empirical_claim is False}
 failed=[k for k,v in checks.items() if not v]
 return {'status':'FINAL_RELEASE_GATE_PASS' if not failed else 'RELEASE_BLOCKED_WITH_EXACT_BLOCKERS','failed':failed}
