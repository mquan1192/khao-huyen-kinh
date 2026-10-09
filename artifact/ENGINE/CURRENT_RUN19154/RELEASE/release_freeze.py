def qualify(p0=0,enabled_p1=0,material_defects=0,feature_creep=0,rc1_portable=True,doc_parity=True,hygiene=True):
 gates={'p0':p0==0,'enabled_p1':enabled_p1==0,'material_defects':material_defects==0,'feature_creep':feature_creep==0,'rc1_portable':rc1_portable,'doc_parity':doc_parity,'hygiene':hygiene}
 f=[k for k,v in gates.items() if not v]
 return {'status':'RELEASE_FREEZE_CANDIDATE' if not f else 'SOAK_BLOCKED','failed':f,'rc2_required':bool(material_defects)}
def version_path():return 'KEEP_RC1_NO_RC2_REQUIRED'
