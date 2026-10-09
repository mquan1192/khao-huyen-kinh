def qualify(p0=0,enabled_p1=0,regression=True,checksum=True,cold_boot=True,claim_firewall=True,guardian=True,freeze=True):
 gates={'p0':p0==0,'enabled_p1':enabled_p1==0,'regression':regression,'checksum':checksum,'cold_boot':cold_boot,'claim_firewall':claim_firewall,'guardian':guardian,'freeze':freeze}
 failed=[k for k,v in gates.items() if not v]
 return {'status':'V0.9.0-RC1_READY' if not failed else 'RC_BLOCKED','failed':failed}
def authority():return {'standalone_rc':True,'canonical_promotion':False,'predictive_claim':False}
