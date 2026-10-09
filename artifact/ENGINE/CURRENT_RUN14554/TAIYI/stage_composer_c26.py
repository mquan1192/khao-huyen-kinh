\
STAGES=('accumulated_count_input','arithmetic_trace','named_palace_counting_profile','upstream_positions','relation_diagnostics')

def compose(*,accumulated_count=None, arithmetic_trace=None, palace_profile=None, positions=None, relation_fn=None):
    trace=[]
    if accumulated_count is None: return {'state':'BLOCKED_MISSING_INPUT','stage':STAGES[0],'trace':trace}
    trace.append(STAGES[0])
    if arithmetic_trace is None: return {'state':'BLOCKED_BY_OPERATOR','stage':STAGES[1],'trace':trace}
    trace.append(STAGES[1])
    if not palace_profile: return {'state':'BLOCKED_BY_PROFILE','stage':STAGES[2],'trace':trace}
    trace.append(STAGES[2])
    if not positions: return {'state':'BLOCKED_MISSING_UPSTREAM_POSITIONS','stage':STAGES[3],'trace':trace}
    trace.append(STAGES[3])
    if relation_fn is None: return {'state':'BLOCKED_BY_OPERATOR','stage':STAGES[4],'trace':trace}
    result=relation_fn(positions)
    trace.append(STAGES[4])
    return {'state':'PROFILE_SPECIFIC_PARTIAL','profile':palace_profile,'relations':result,'trace':trace}

def full_engine_ready(): return False
