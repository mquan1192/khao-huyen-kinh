def provenance_coverage(items):
 if not items:return {'count':0,'covered':0,'coverage':None}
 covered=sum(bool(x.get('provenance')) for x in items);return {'count':len(items),'covered':covered,'coverage':covered/len(items)}
def material_gaps(items): return tuple(x.get('id','?') for x in items if x.get('status') in {'MISSING','UNVERIFIED','BLOCKED','PARTIAL'})
def build_audit(*,job_id,dataset_fp,model_fp,items,evidence_status):
 cov=provenance_coverage(items);gaps=material_gaps(items)
 return {'job_id':job_id,'dataset_fp':dataset_fp,'model_fp':model_fp,'provenance':cov,'material_gaps':gaps,'evidence_status':evidence_status,'decision_safe':not gaps and cov['coverage']==1.0,'status':'AUDIT_REPORT'}
