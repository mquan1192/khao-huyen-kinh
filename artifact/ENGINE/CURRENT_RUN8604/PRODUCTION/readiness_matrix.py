DIMENSIONS=('technical','continuity','source_provenance','empirical')
def readiness(state):
 tech=all(state.get(k,False) for k in ('api_stable','repro_bundle','lineage','benchmark','full_regression'))
 continuity=all(state.get(k,False) for k in ('guardian_embedded','handoff_verified'))
 source=state.get('source_provenance_grade') in {'A','B'}
 empirical=state.get('empirical_status') in {'QUALIFIED_EXPERIMENTAL_CANDIDATE','QUALIFIED_PROSPECTIVE_CANDIDATE'}
 dims={'technical':tech,'continuity':continuity,'source_provenance':source,'empirical':empirical}
 if not tech or not continuity:return {'status':'NOT_RELEASE_READY','dimensions':dims,'predictive_claim':False}
 if not empirical:return {'status':'RESEARCH_PLATFORM_RELEASE_CANDIDATE','dimensions':dims,'predictive_claim':False}
 return {'status':'EMPIRICALLY_QUALIFIED_RELEASE_CANDIDATE','dimensions':dims,'predictive_claim':True}
def blockers(state):return tuple(k for k,v in readiness(state)['dimensions'].items() if not v)
