def production_gate(state):
 required=('versioned_job_schema','validated_dataset_snapshot','atomic_persistence','migration_registry','audit_report','benchmark_bundle','full_regression_pass')
 blockers=tuple(k for k in required if not state.get(k,False))
 if blockers:return {'status':'NOT_PRODUCTION_READY_CANDIDATE','blockers':blockers,'empirical_claim':False}
 return {'status':'PRODUCTION_SUBSTRATE_CLOSED_CANDIDATE','blockers':(),'empirical_claim':bool(state.get('empirical_qualification',False))}
def operational_mode(state):
 g=production_gate(state)
 if g['status']!='PRODUCTION_SUBSTRATE_CLOSED_CANDIDATE':return 'BLOCKED'
 return 'RESEARCH_OPERATIONAL' if not g['empirical_claim'] else 'EMPIRICALLY_QUALIFIED_OPERATIONAL'
