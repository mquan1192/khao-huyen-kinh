PRIORITY_ORDER=('REAL_DATASET_PROSPECTIVE_EVAL','ZIWEI_UNRESOLVED_WITNESS','HISTORICAL_VN_CALENDAR','DLR_SPECIALS','QIMEN_TAIYI_QIZHENG_SOURCE_MATERIALIZATION','SEQUENCE_SCALE_PERFORMANCE')
def horizon_close(state):
 if state.get('current_run')!=8654:raise ValueError('wrong horizon')
 if not state.get('c6_tests_pass',False):return {'status':'HORIZON_NOT_CLOSED','next_plan':None,'auto_extend':False}
 empirical=state.get('empirical_status','NO_RELIABLE_BASIS_NO_REAL_DATASET')
 open_items=tuple(state.get('open_items',()))
 return {'status':'HORIZON_CLOSED_CANDIDATE','empirical_status':empirical,'open_items':open_items,'auto_extend':False,'next_plan':'REPLAN_REQUIRED'}
def prioritize(state):
 p=[]
 if not state.get('real_dataset',False):p.append('REAL_DATASET_PROSPECTIVE_EVAL')
 for x in PRIORITY_ORDER[1:]:
  if x in set(state.get('blockers',())):p.append(x)
 return tuple(p)
def next_horizon(state):
 if not state.get('explicit_replan_approved',False):return {'status':'WAIT_REPLAN','start_run':8655,'end_run':None}
 span=int(state.get('approved_span',300))
 if span<50 or span>1800:raise ValueError('span')
 return {'status':'PLANNED','start_run':8655,'end_run':8654+span}
