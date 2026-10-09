def build_output(*,deterministic,statistical,symbolic,integrated,evidence,baseline,falsification,uncertainty):
 status=evidence.get('status','NO_RELIABLE_BASIS')
 return {'status':status,'deterministic_pattern':deterministic,'statistical_candidates':statistical,'traditional_symbolic_candidates':symbolic,'integrated_candidates':integrated if status!='NO_RELIABLE_BASIS' else tuple(integrated),'baseline':baseline,'falsification':falsification,'uncertainty':uncertainty,'score_is_probability':False}
def can_claim_probability(output): return bool(output.get('calibration')) and output.get('calibration',{}).get('validated') is True
