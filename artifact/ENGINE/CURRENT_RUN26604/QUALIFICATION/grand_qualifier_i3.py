def qualify(*,scenario_gate,capability_truth,debt_gate,continuity_gate,regression_pass=True,static_pass=True,checksum_pass=True):
 gates={'scenario':scenario_gate,'capability_truth':capability_truth,'debt_conflict':debt_gate,'continuity':continuity_gate,'regression':regression_pass,'static':static_pass,'checksum':checksum_pass}
 ok=all(gates.values())
 return {'state':'DEVELOPMENT_CHECKPOINT_QUALIFIED' if ok else 'QUALIFICATION_BLOCKED','gates':gates,'release_action':'NONE','canonical_promotion':False,'empirical_state':'NO_RELIABLE_BASIS_NO_REAL_DATASET'}
