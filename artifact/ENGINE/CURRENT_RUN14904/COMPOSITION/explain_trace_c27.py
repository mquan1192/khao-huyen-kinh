ACTIONS={'KEEP_COMPONENT','SUPPRESS_DEPENDENT_DUPLICATE','BLOCK_CONFLICT','PRESERVE_PROFILE_SPLIT'}
def trace_row(*,input_id,claim_class,profile,evidence_ref,action,reason):
 if action not in ACTIONS: raise ValueError('unsupported action')
 if not all([input_id,claim_class,evidence_ref,reason]): raise ValueError('trace provenance incomplete')
 return {'input_id':input_id,'claim_class':claim_class,'profile':profile,'evidence_ref':evidence_ref,'action':action,'reason':reason}
def audit(rows):
 required={'input_id','claim_class','profile','evidence_ref','action','reason'}
 return {'complete':all(required<=set(r) and r['evidence_ref'] for r in rows),'probability':None,'rows':len(rows)}
